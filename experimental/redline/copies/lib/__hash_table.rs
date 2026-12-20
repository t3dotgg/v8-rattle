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

use crate::experimental::redline::copies::lib::__functional::hash::{
    hash_Statement_ptr, hash_const_Identifier_ptr, hash_vector_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__functional::operations::{
    equal_to_Statement_ptr, equal_to_const_Identifier_ptr, equal_to_vector_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_2a07, allocator_2a91, allocator_339c, allocator_437f, allocator_53bf, allocator_5b20, allocator_62ed,
    allocator_9f25, allocator_9f38, allocator_a261, allocator_a2b0, allocator_ce58, allocator_d109, allocator_e982,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_0642, allocator_traits_1b6b, allocator_traits_4836, allocator_traits_4ca0, allocator_traits_5772,
    allocator_traits_5bd5, allocator_traits_5da0, allocator_traits_6470, allocator_traits_66f4, allocator_traits_74c2,
    allocator_traits_9c10, allocator_traits_d059, allocator_traits_d695, allocator_traits_ebc2,
};
use crate::experimental::redline::copies::lib::__memory::construct_at::{
    __construct_at_1293, __construct_at_3a4b, __construct_at_760e, __construct_at_9dbe, __construct_at_c7a9,
    __construct_at_db1c, __construct_at_de88, __construct_at_e5b1, __destroy_at_1cd0, __destroy_at_d0a1,
    __destroy_at_fd00,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    pointer_traits_0355, pointer_traits_56c4, pointer_traits_d162, pointer_traits_e0a1, pointer_traits_e6ec,
    pointer_traits_fb33, pointer_traits_pair_const_string_Action_ptr, pointer_traits_pair_const_u32_i32_ptr,
    pointer_traits_pair_const_u32_vector_usize_ptr,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_1ee2, unique_ptr_4b8f, unique_ptr_523b, unique_ptr_5867, unique_ptr_63d1, unique_ptr_692f,
    unique_ptr_9338, unique_ptr_9abb, unique_ptr_9e5e, unique_ptr_a91a, unique_ptr_bb82, unique_ptr_cc21,
    unique_ptr_d00c, unique_ptr_dc03,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_16c4, pair_1b66, pair_670a, pair_7346, pair_bfe9, pair_cab6, pair_const_string_Action,
    pair_const_string_view_BindingInfo, pair_const_u32_vector_usize, pair_e91c,
};
use crate::experimental::redline::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_0d49, __try_key_extraction_1009, __try_key_extraction_Statement_ptr_6a6b,
    __try_key_extraction_string_Lambda_6ce0, __try_key_extraction_string_view_1c83,
    __try_key_extraction_u32_Lambda_0125, __try_key_extraction_u32_Lambda_2a64, __try_key_extraction_u32_Lambda_6c5d,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_Statement_ptr;
use crate::experimental::redline::copies::lib::tuple::tuple_BindingInfo_ref;
use crate::experimental::redline::copies::lib::unordered_map::{
    __unordered_map_equal_string_7fdb, __unordered_map_equal_string_view_6a73, __unordered_map_equal_u32_6d13,
    __unordered_map_equal_u32_99e5, __unordered_map_hasher_string_3a30, __unordered_map_hasher_string_view_de01,
    __unordered_map_hasher_u32_1154, __unordered_map_hasher_u32_1d84,
};
use crate::experimental::redline::fast::ast::{Identifier, Statement};
use crate::imports::{__libcpp_verbose_abort_87ddb, __next_prime};
use crate::lib::__hash_table::{
    __Cr___constrain_hash_usize_usize_de357, __Cr___is_hash_power2_usize_fbbcd, __Cr___next_hash_pow2_usize_6a6e2,
};
use crate::lib::__math::rounding_functions::__math_ceil_f32_c1fa4;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::__hash_table::{
    __hash_iterator_beac, __hash_node_425e, __hash_node_6bfd, __hash_node_base_3bbe, __hash_node_base_8948,
    __hash_node_destructor_041f, __hash_table_6d31,
};
use crate::src::copies::lib::__memory::allocator::allocator_be7e;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_11bf;
use crate::src::copies::lib::__memory::pointer_traits::pointer_traits_a6e1;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_968b, unique_ptr_cecc};
use crate::src::copies::lib::__utility::pair::{pair_6d7b, pair_const_u32_i32};
use crate::src::copies::lib::tuple::{__Cr_tuple_u32_ref_08377, tuple_string_view_ref};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_022f {
    pub __next_: *mut __hash_node_base_022f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_04d4 {
    pub __next_: *mut __hash_node_base_04d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_7f0f {
    pub __next_: *mut __hash_node_base_7f0f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_95dd {
    pub __next_: *mut __hash_node_base_95dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_da79 {
    pub __next_: *mut __hash_node_base_da79,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_base_b30a {
    pub __next_: *mut __hash_node_base_b30a,
}

impl __hash_node_base_022f {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_e0a1::pointer_to(this) }
}

impl __hash_node_base_04d4 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_fb33::pointer_to(this) }
}

impl __hash_node_base_7f0f {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_e6ec::pointer_to(this) }
}

impl __hash_node_base_95dd {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_d162::pointer_to(this) }
}

impl __hash_node_base_da79 {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_0355::pointer_to(this) }
}

impl __hash_node_base_b30a {
    #[inline]
    pub unsafe fn __ptr(this: *mut Self) -> *mut Self { pointer_traits_56c4::pointer_to(this) }
}

impl __hash_node_base_022f {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_const_Identifier_ptr_void_ptr {
        pointer_traits_e0a1::pointer_to(this) as *mut __hash_node_const_Identifier_ptr_void_ptr
    }
}

impl __hash_node_base_04d4 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_Statement_ptr_void_ptr {
        pointer_traits_fb33::pointer_to(this) as *mut __hash_node_Statement_ptr_void_ptr
    }
}

impl __hash_node_base_7f0f {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_2135 {
        pointer_traits_e6ec::pointer_to(this) as *mut __hash_node_2135
    }
}

impl __hash_node_base_95dd {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_bf56 {
        pointer_traits_d162::pointer_to(this) as *mut __hash_node_bf56
    }
}

impl __hash_node_base_8948 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_425e {
        pointer_traits_a6e1::pointer_to(this) as *mut __hash_node_425e
    }
}

impl __hash_node_base_da79 {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_b13c {
        pointer_traits_0355::pointer_to(this) as *mut __hash_node_b13c
    }
}

impl __hash_node_base_b30a {
    #[inline]
    pub unsafe fn __upcast(this: *mut Self) -> *mut __hash_node_5706 {
        pointer_traits_56c4::pointer_to(this) as *mut __hash_node_5706
    }
}

impl __hash_node_base_022f {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize {
        (*(this as *const __hash_node_const_Identifier_ptr_void_ptr)).__hash_
    }
}

impl __hash_node_base_04d4 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_Statement_ptr_void_ptr)).__hash_ }
}

impl __hash_node_base_7f0f {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_2135)).__hash_ }
}

impl __hash_node_base_95dd {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_bf56)).__hash_ }
}

impl __hash_node_base_da79 {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_b13c)).__hash_ }
}

impl __hash_node_base_b30a {
    #[inline]
    pub unsafe fn __hash(this: *const Self) -> usize { (*(this as *const __hash_node_5706)).__hash_ }
}

impl __hash_node_base_022f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_04d4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_7f0f {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_95dd {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_da79 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_b30a {
    #[inline]
    pub unsafe fn new() -> Self { Self { __next_: std::ptr::null_mut::<Self>() } }
}

impl __hash_node_base_022f {
    #[inline]
    pub unsafe fn new___hash_node_base_022f_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_04d4 {
    #[inline]
    pub unsafe fn new___hash_node_base_04d4_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_7f0f {
    #[inline]
    pub unsafe fn new___hash_node_base_7f0f_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_95dd {
    #[inline]
    pub unsafe fn new___hash_node_base_95dd_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_8948 {
    #[inline]
    pub unsafe fn new___hash_node_base_8948_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_da79 {
    #[inline]
    pub unsafe fn new___hash_node_base_da79_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

impl __hash_node_base_b30a {
    #[inline]
    pub unsafe fn new___hash_node_base_b30a_ptr(__next: *mut Self) -> Self { Self { __next_: __next } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_const_Identifier_ptr_void_ptr {
    pub base: __hash_node_base_022f,
    pub __hash_: usize,
    pub __value_: *const Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_Statement_ptr_void_ptr {
    pub base: __hash_node_base_04d4,
    pub __hash_: usize,
    pub __value_: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_2135 {
    pub base: __hash_node_base_7f0f,
    pub __hash_: usize,
    pub __value_: pair_const_string_Action,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_bf56 {
    pub base: __hash_node_base_95dd,
    pub __hash_: usize,
    pub __value_: pair_const_string_view_BindingInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_b13c {
    pub base: __hash_node_base_da79,
    pub __hash_: usize,
    pub __value_: pair_const_u32_vector_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_5706 {
    pub base: __hash_node_base_b30a,
    pub __hash_: usize,
    pub __value_: *mut vector_Statement_ptr,
}

impl __hash_node_const_Identifier_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *const Identifier { &raw mut (*this).__value_ }
}

impl __hash_node_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut Statement { &raw mut (*this).__value_ }
}

impl __hash_node_2135 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_Action { &raw mut (*this).__value_ }
}

impl __hash_node_bf56 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_view_BindingInfo { &raw mut (*this).__value_ }
}

impl __hash_node_425e {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_u32_i32 { &raw mut (*this).__value_ }
}

impl __hash_node_b13c {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_u32_vector_usize { &raw mut (*this).__value_ }
}

impl __hash_node_5706 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut vector_Statement_ptr { &raw mut (*this).__value_ }
}

impl __hash_node_const_Identifier_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_a0c5(this: *mut Self, __hash: usize, __na: allocator_2a07, __args: *const Identifier) {
        *(this as *mut __hash_node_base_022f) =
            __hash_node_base_022f::new___hash_node_base_022f_ptr(std::ptr::null_mut::<__hash_node_base_022f>());
        (*this).__hash_ = __hash;
        allocator_traits_5bd5::construct_ee38(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_Statement_ptr_void_ptr {
    #[inline]
    pub unsafe fn ctor_5502(this: *mut Self, __hash: usize, __na: allocator_a2b0, __args: *mut Statement) {
        *(this as *mut __hash_node_base_04d4) =
            __hash_node_base_04d4::new___hash_node_base_04d4_ptr(std::ptr::null_mut::<__hash_node_base_04d4>());
        (*this).__hash_ = __hash;
        allocator_traits_1b6b::construct_Statement_ptr_0e0d(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_2135 {
    #[inline]
    pub unsafe fn ctor_22b3(
        this: *mut Self,
        __hash: usize,
        __na: allocator_e982,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_7f0f) =
            __hash_node_base_7f0f::new___hash_node_base_7f0f_ptr(std::ptr::null_mut::<__hash_node_base_7f0f>());
        (*this).__hash_ = __hash;
        allocator_traits_5da0::construct_ef43(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_bf56 {
    #[inline]
    pub unsafe fn ctor_d122(
        this: *mut Self,
        __hash: usize,
        __na: allocator_5b20,
        __args: piecewise_construct_t,
        __args_4: tuple_string_view_ref,
        __args_5: tuple_BindingInfo_ref,
    ) {
        *(this as *mut __hash_node_base_95dd) =
            __hash_node_base_95dd::new___hash_node_base_95dd_ptr(std::ptr::null_mut::<__hash_node_base_95dd>());
        (*this).__hash_ = __hash;
        allocator_traits_d695::construct_9733(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_425e {
    #[inline]
    pub unsafe fn ctor_f8bd(
        this: *mut Self,
        __hash: usize,
        __na: allocator_a261,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_08377,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_8948) =
            __hash_node_base_8948::new___hash_node_base_8948_ptr(std::ptr::null_mut::<__hash_node_base_8948>());
        (*this).__hash_ = __hash;
        allocator_traits_5772::construct_f97b(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_b13c {
    #[inline]
    pub unsafe fn ctor_1a84(
        this: *mut Self,
        __hash: usize,
        __na: allocator_62ed,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_08377,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_da79) =
            __hash_node_base_da79::new___hash_node_base_da79_ptr(std::ptr::null_mut::<__hash_node_base_da79>());
        (*this).__hash_ = __hash;
        allocator_traits_4ca0::construct_c769(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_6bfd {
    #[inline]
    pub unsafe fn ctor_6f3f(
        this: *mut Self,
        __hash: usize,
        __na: allocator_be7e,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_08377,
        __args_5: tuple,
    ) {
        *(this as *mut __hash_node_base_3bbe) =
            __hash_node_base_3bbe::new___hash_node_base_3bbe_ptr(std::ptr::null_mut::<__hash_node_base_3bbe>());
        (*this).__hash_ = __hash;
        allocator_traits_11bf::construct_103e(__na, Self::__get_value(this), __args, __args_4, __args_5);
    }
}

impl __hash_node_5706 {
    #[inline]
    pub unsafe fn ctor_d157(this: *mut Self, __hash: usize, __na: allocator_2a91, __args: *mut vector_Statement_ptr) {
        *(this as *mut __hash_node_base_b30a) =
            __hash_node_base_b30a::new___hash_node_base_b30a_ptr(std::ptr::null_mut::<__hash_node_base_b30a>());
        (*this).__hash_ = __hash;
        allocator_traits_4836::construct_15ba(__na, Self::__get_value(this), __args);
    }
}

impl __hash_node_2135 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_bf56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl __hash_node_b13c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_b4e0 {
    pub __node_: *mut __hash_node_base_022f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_fff6 {
    pub __node_: *mut __hash_node_base_04d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_e46a {
    pub __node_: *mut __hash_node_base_7f0f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_a5f8 {
    pub __node_: *mut __hash_node_base_95dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_f035 {
    pub __node_: *mut __hash_node_base_8948,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_cd86 {
    pub __node_: *mut __hash_node_base_da79,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_iterator_e875 {
    pub __node_: *mut __hash_node_base_b30a,
}

impl __hash_iterator_e46a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_Action {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_2135::__get_value(__hash_node_base_7f0f::__upcast(self.__node_))
    }
}

impl __hash_iterator_a5f8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_view_BindingInfo {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:246: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        __hash_node_bf56::__get_value(__hash_node_base_95dd::__upcast(self.__node_))
    }
}

impl __hash_iterator_e46a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_Action {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_string_Action_ptr::pointer_to(__hash_node_2135::__get_value(
            __hash_node_base_7f0f::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_f035 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_i32 {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_u32_i32_ptr::pointer_to(__hash_node_425e::__get_value(
            __hash_node_base_8948::__upcast(self.__node_),
        ))
    }
}

impl __hash_iterator_cd86 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_u32_vector_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:252: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container iterator\n".as_ptr()));
        pointer_traits_pair_const_u32_vector_usize_ptr::pointer_to(__hash_node_b13c::__get_value(
            __hash_node_base_da79::__upcast(self.__node_),
        ))
    }
}

#[inline]
pub unsafe fn op_eq___hash_iterator_e46a_ref(__x: __hash_iterator_e46a, __y: __hash_iterator_e46a) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq(__x: __hash_iterator_a5f8, __y: __hash_iterator_a5f8) -> bool { __x.__node_ == __y.__node_ }

impl __hash_iterator_b4e0 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_022f) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_fff6 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_04d4) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_e46a {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_7f0f) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_a5f8 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_95dd) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_f035 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_8948) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_cd86 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_da79) -> Self { Self { __node_: __node } }
}

impl __hash_iterator_e875 {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_b30a) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_ae57 {
    pub __node_: *mut __hash_node_base_022f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_b285 {
    pub __node_: *mut __hash_node_base_04d4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_4c8f {
    pub __node_: *mut __hash_node_base_da79,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_const_iterator_6210 {
    pub __node_: *mut __hash_node_base_b30a,
}

impl __hash_const_iterator_ae57 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_b4e0) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_b285 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_fff6) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_6210 {
    #[inline]
    pub unsafe fn new(__x: __hash_iterator_e875) -> Self { Self { __node_: __x.__node_ } }
}

impl __hash_const_iterator_4c8f {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_u32_vector_usize {
        rt::check!(!self.__node_.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"__hash_table:315: libc++ Hardening assertion __node_ != nullptr failed: Attempted to dereference a non-dereferenceable unordered container const_iterator\n".as_ptr()));
        __hash_node_b13c::__get_value(__hash_node_base_da79::__upcast(self.__node_))
    }
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_4c8f_ref(
    __x: __hash_const_iterator_4c8f,
    __y: __hash_const_iterator_4c8f,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_b285_ref(
    __x: __hash_const_iterator_b285,
    __y: __hash_const_iterator_b285,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_6210_ref(
    __x: __hash_const_iterator_6210,
    __y: __hash_const_iterator_6210,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_eq___hash_const_iterator_ae57_ref(
    __x: __hash_const_iterator_ae57,
    __y: __hash_const_iterator_ae57,
) -> bool {
    __x.__node_ == __y.__node_
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_b285_ref(
    __x: __hash_const_iterator_b285,
    __y: __hash_const_iterator_b285,
) -> bool {
    !op_eq___hash_const_iterator_b285_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __hash_const_iterator_6210, __y: __hash_const_iterator_6210) -> bool {
    !op_eq___hash_const_iterator_6210_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___hash_const_iterator_ae57_ref(
    __x: __hash_const_iterator_ae57,
    __y: __hash_const_iterator_ae57,
) -> bool {
    !op_eq___hash_const_iterator_ae57_ref(__x, __y)
}

impl __hash_const_iterator_ae57 {
    #[inline]
    pub unsafe fn new___hash_node_base_022f_ptr(__node: *mut __hash_node_base_022f) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_b285 {
    #[inline]
    pub unsafe fn new___hash_node_base_04d4_ptr(__node: *mut __hash_node_base_04d4) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_4c8f {
    #[inline]
    pub unsafe fn new(__node: *mut __hash_node_base_da79) -> Self { Self { __node_: __node } }
}

impl __hash_const_iterator_6210 {
    #[inline]
    pub unsafe fn new___hash_node_base_b30a_ptr(__node: *mut __hash_node_base_b30a) -> Self { Self { __node_: __node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_bb7c {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_e9db {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_2f14 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_3537 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_b972 {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_287b {
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bucket_list_deallocator_3443 {
    pub __size_: usize,
}

impl __bucket_list_deallocator_bb7c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_e9db {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_2f14 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_3537 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_b972 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_287b {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_3443 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __size_: 0 } }
}

impl __bucket_list_deallocator_bb7c {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_e9db {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_2f14 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_3537 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_b972 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_287b {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_3443 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __bucket_list_deallocator_bb7c {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_e9db {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_2f14 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_3537 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_b972 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_287b {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_3443 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __bucket_list_deallocator_bb7c {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_339c { this as *mut allocator_339c }
}

impl __bucket_list_deallocator_e9db {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_ce58 { this as *mut allocator_ce58 }
}

impl __bucket_list_deallocator_2f14 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_9f25 { this as *mut allocator_9f25 }
}

impl __bucket_list_deallocator_3537 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_437f { this as *mut allocator_437f }
}

impl __bucket_list_deallocator_b972 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_53bf { this as *mut allocator_53bf }
}

impl __bucket_list_deallocator_287b {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_9f38 { this as *mut allocator_9f38 }
}

impl __bucket_list_deallocator_3443 {
    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator_d109 { this as *mut allocator_d109 }
}

impl __bucket_list_deallocator_bb7c {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_022f) {
        allocator_traits_ebc2::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_e9db {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_04d4) {
        allocator_traits_9c10::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_2f14 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_7f0f) {
        allocator_traits_66f4::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_3537 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_95dd) {
        allocator_traits_0642::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_b972 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_8948) {
        allocator_traits_d059::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_287b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_da79) {
        allocator_traits_74c2::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

impl __bucket_list_deallocator_3443 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut *mut __hash_node_base_b30a) {
        allocator_traits_6470::deallocate(Self::__alloc(this), __p, *Self::size(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_d7b8 {
    pub __na_: *mut allocator_2a07,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_5682 {
    pub __na_: *mut allocator_a2b0,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_76f7 {
    pub __na_: *mut allocator_e982,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_d647 {
    pub __na_: *mut allocator_5b20,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_b018 {
    pub __na_: *mut allocator_a261,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_4c6e {
    pub __na_: *mut allocator_62ed,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_node_destructor_05f0 {
    pub __na_: *mut allocator_2a91,
    pub __value_constructed: bool,
}

impl __hash_node_destructor_d7b8 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_2a07, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_5682 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_a2b0, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_76f7 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e982, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_d647 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_5b20, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_b018 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_a261, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_4c6e {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_62ed, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_05f0 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_2a91, __constructed: bool) -> Self {
        Self { __na_: __na, __value_constructed: __constructed }
    }
}

impl __hash_node_destructor_d7b8 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_const_Identifier_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_5bd5::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_5682 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_Statement_ptr_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_1b6b::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_76f7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_2135) {
        if (*this).__value_constructed {
            allocator_traits_5da0::destroy_pair_const_string_Action_0(
                *(*this).__na_,
                __hash_node_2135::__get_value(__p),
            );
            __destroy_at_1cd0(__p);
        }
        if !__p.is_null() {
            allocator_traits_5da0::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_d647 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_bf56) {
        if (*this).__value_constructed {
            allocator_traits_d695::destroy_82ee(*(*this).__na_, __hash_node_bf56::__get_value(__p));
            __destroy_at_fd00(__p);
        }
        if !__p.is_null() {
            allocator_traits_d695::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_b018 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_425e) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_5772::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_4c6e {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_b13c) {
        if (*this).__value_constructed {
            allocator_traits_4ca0::destroy_pair_const_u32_vector_usize_0(
                *(*this).__na_,
                __hash_node_b13c::__get_value(__p),
            );
            __destroy_at_d0a1(__p);
        }
        if !__p.is_null() {
            allocator_traits_4ca0::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __hash_node_destructor_05f0 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __hash_node_5706) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4836::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_fb29 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_4b8f,
    pub __first_node_: __hash_node_base_022f,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_Statement_ptr_1078 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_692f,
    pub __first_node_: __hash_node_base_04d4,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_458e {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_d00c,
    pub __first_node_: __hash_node_base_7f0f,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_87be {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_bb82,
    pub __first_node_: __hash_node_base_95dd,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4fd5 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_9abb,
    pub __first_node_: __hash_node_base_8948,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1623 {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_cc21,
    pub __first_node_: __hash_node_base_da79,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ecbd {
    // --- Member data begin ---
    pub __bucket_list_: unique_ptr_1ee2,
    pub __first_node_: __hash_node_base_b30a,
    pub __size_: usize,
    pub __max_load_factor_: f32,
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size_ }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn size_const(this: *const Self) -> usize { (*this).__size_ }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_const_Identifier_ptr {
        this as *mut hash_const_Identifier_ptr
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_Statement_ptr { this as *mut hash_Statement_ptr }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_3a30 {
        this as *mut __unordered_map_hasher_string_3a30
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_string_view_de01 {
        this as *mut __unordered_map_hasher_string_view_de01
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_u32_1154 {
        this as *mut __unordered_map_hasher_u32_1154
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut __unordered_map_hasher_u32_1d84 {
        this as *mut __unordered_map_hasher_u32_1d84
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut hash_vector_Statement_ptr_ptr {
        this as *mut hash_vector_Statement_ptr_ptr
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const hash_const_Identifier_ptr {
        this as *const hash_const_Identifier_ptr
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const hash_Statement_ptr {
        this as *const hash_Statement_ptr
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const __unordered_map_hasher_u32_1d84 {
        this as *const __unordered_map_hasher_u32_1d84
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn hash_function_const(this: *const Self) -> *const hash_vector_Statement_ptr_ptr {
        this as *const hash_vector_Statement_ptr_ptr
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor_ }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_const_Identifier_ptr {
        this as *mut equal_to_const_Identifier_ptr
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_Statement_ptr { this as *mut equal_to_Statement_ptr }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_7fdb {
        this as *mut __unordered_map_equal_string_7fdb
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_string_view_6a73 {
        this as *mut __unordered_map_equal_string_view_6a73
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_u32_99e5 {
        this as *mut __unordered_map_equal_u32_99e5
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut __unordered_map_equal_u32_6d13 {
        this as *mut __unordered_map_equal_u32_6d13
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut equal_to_vector_Statement_ptr_ptr {
        this as *mut equal_to_vector_Statement_ptr_ptr
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const equal_to_const_Identifier_ptr {
        this as *const equal_to_const_Identifier_ptr
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const equal_to_Statement_ptr {
        this as *const equal_to_Statement_ptr
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const __unordered_map_equal_u32_6d13 {
        this as *const __unordered_map_equal_u32_6d13
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn key_eq_const(this: *const Self) -> *const equal_to_vector_Statement_ptr_ptr {
        this as *const equal_to_vector_Statement_ptr_ptr
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_2a07 { this as *mut allocator_2a07 }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_a2b0 { this as *mut allocator_a2b0 }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e982 { this as *mut allocator_e982 }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_5b20 { this as *mut allocator_5b20 }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_a261 { this as *mut allocator_a261 }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_62ed { this as *mut allocator_62ed }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_2a91 { this as *mut allocator_2a91 }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn __emplace_unique_Identifier_ptr_ref(this: *mut Self, __args: *const *const Identifier) -> pair_cab6 {
        __try_key_extraction_1009(
            __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_792 { this_: this },
            __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn __emplace_unique_Statement_ptr_ref(this: *mut Self, __args: *const *mut Statement) -> pair_16c4 {
        __try_key_extraction_Statement_ptr_6a6b(
            __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_792 { this_: this },
            __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn __emplace_unique_58a3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_e91c {
        __try_key_extraction_string_Lambda_6ce0(
            __hash_table_458e___emplace_unique_58a3_Lambda_792 { this_: this },
            __hash_table_458e___emplace_unique_58a3_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn __emplace_unique_4ef4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_string_view_ref,
        __args_3: *mut tuple_BindingInfo_ref,
    ) -> pair_bfe9 {
        __try_key_extraction_string_view_1c83(
            __hash_table_87be___emplace_unique_4ef4_Lambda_792 { this_: this },
            __hash_table_87be___emplace_unique_4ef4_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn __emplace_unique_689c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_08377,
        __args_3: *mut tuple,
    ) -> pair_670a {
        __try_key_extraction_u32_Lambda_6c5d(
            __hash_table_4fd5___emplace_unique_689c_Lambda_792 { this_: this },
            __hash_table_4fd5___emplace_unique_689c_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn __emplace_unique_ccec(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_08377,
        __args_3: *mut tuple,
    ) -> pair_1b66 {
        __try_key_extraction_u32_Lambda_0125(
            __hash_table_1623___emplace_unique_ccec_Lambda_792 { this_: this },
            __hash_table_1623___emplace_unique_ccec_Lambda_841 { this_: this },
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
        __args_2: *mut __Cr_tuple_u32_ref_08377,
        __args_3: *mut tuple,
    ) -> pair_6d7b {
        __try_key_extraction_u32_Lambda_2a64(
            __hash_table_6d31___emplace_unique_b220_Lambda_792 { this_: this },
            __hash_table_6d31___emplace_unique_b220_Lambda_841 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn __emplace_unique_vector_Statement_ptr_ptr_ref(
        this: *mut Self,
        __args: *const *mut vector_Statement_ptr,
    ) -> pair_7346 {
        __try_key_extraction_0d49(
            __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_792 { this_: this },
            __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_841 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4fd5___emplace_unique_689c_Lambda_792 {
    pub this_: *mut __hash_table_4fd5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6d31___emplace_unique_b220_Lambda_792 {
    pub this_: *mut __hash_table_6d31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_792 {
    pub this_: *mut __hash_table_ecbd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_87be___emplace_unique_4ef4_Lambda_792 {
    pub this_: *mut __hash_table_87be,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_458e___emplace_unique_58a3_Lambda_792 {
    pub this_: *mut __hash_table_458e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_792 {
    pub this_: *mut __hash_table_fb29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_792 {
    pub this_: *mut __hash_table_Statement_ptr_1078,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1623___emplace_unique_ccec_Lambda_792 {
    pub this_: *mut __hash_table_1623,
}

impl __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const Identifier,
        __args2: *const *const Identifier,
    ) -> pair_cab6 {
        let hash: usize = (*__hash_table_fb29::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_fb29::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_022f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_4b8f::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_022f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_022f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_022f::__hash(nd) == hash
                            && (*__hash_table_fb29::key_eq((*this).this_)).call(
                                *__hash_node_const_Identifier_ptr_void_ptr::__get_value(
                                    __hash_node_base_022f::__upcast(nd),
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
                let mut h = __hash_table_fb29::__construct_node_hash_Identifier_ptr_ref((*this).this_, hash, *__args2);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_fb29::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_fb29::max_load_factor((*this).this_)
                {
                    __hash_table_fb29::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_fb29::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_fb29::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_fb29::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_4b8f::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_022f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_63d1::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_022f::__ptr(unique_ptr_63d1::get(&raw const h) as *mut __hash_node_base_022f);
                    // fix up __bucket_list_
                    *unique_ptr_4b8f::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_63d1::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_4b8f::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_022f::__hash((*unique_ptr_63d1::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_022f::__ptr(
                            unique_ptr_63d1::get(&raw const h) as *mut __hash_node_base_022f
                        );
                    }
                } else {
                    (*unique_ptr_63d1::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_63d1::get(&raw const h) as *mut __hash_node_base_022f;
                }
                nd = unique_ptr_63d1::release(&raw mut h) as *mut __hash_node_base_022f;
                // increment size
                let p_2 = __hash_table_fb29::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_cab6::new_a820(__hash_iterator_b4e0::new(nd), inserted)
    }
}

impl __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const *mut Statement, __args2: *const *mut Statement) -> pair_16c4 {
        let hash: usize = (*__hash_table_Statement_ptr_1078::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_Statement_ptr_1078::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_04d4>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_692f::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_04d4::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_04d4::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_04d4::__hash(nd) == hash
                            && (*__hash_table_Statement_ptr_1078::key_eq((*this).this_)).call(
                                *__hash_node_Statement_ptr_void_ptr::__get_value(__hash_node_base_04d4::__upcast(nd)),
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
                let mut h = __hash_table_Statement_ptr_1078::__construct_node_hash_Statement_ptr_ref(
                    (*this).this_,
                    hash,
                    *__args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_Statement_ptr_1078::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_Statement_ptr_1078::max_load_factor((*this).this_)
                {
                    __hash_table_Statement_ptr_1078::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_Statement_ptr_1078::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_Statement_ptr_1078::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_Statement_ptr_1078::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_692f::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_04d4::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9e5e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_04d4::__ptr(unique_ptr_9e5e::get(&raw const h) as *mut __hash_node_base_04d4);
                    // fix up __bucket_list_
                    *unique_ptr_692f::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_9e5e::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_692f::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_04d4::__hash((*unique_ptr_9e5e::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_04d4::__ptr(
                            unique_ptr_9e5e::get(&raw const h) as *mut __hash_node_base_04d4
                        );
                    }
                } else {
                    (*unique_ptr_9e5e::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9e5e::get(&raw const h) as *mut __hash_node_base_04d4;
                }
                nd = unique_ptr_9e5e::release(&raw mut h) as *mut __hash_node_base_04d4;
                // increment size
                let p_2 = __hash_table_Statement_ptr_1078::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_16c4::new_fdac(__hash_iterator_fff6::new(nd), inserted)
    }
}

impl __hash_table_458e___emplace_unique_58a3_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_e91c {
        let hash: usize = (*__hash_table_458e::hash_function((*this).this_)).call(__key);
        let mut bc = __hash_table_458e::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_7f0f>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_d00c::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_7f0f::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_7f0f::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_7f0f::__hash(nd) == hash
                            && (*__hash_table_458e::key_eq((*this).this_))
                                .call(__hash_node_2135::__get_value(__hash_node_base_7f0f::__upcast(nd)), __key)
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
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_458e::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_458e::max_load_factor((*this).this_)
                {
                    __hash_table_458e::__rehash_unique(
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
                let mut pn = *unique_ptr_d00c::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_7f0f::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_5867::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_7f0f::__ptr(unique_ptr_5867::get(&raw const h) as *mut __hash_node_base_7f0f);
                    // fix up __bucket_list_
                    *unique_ptr_d00c::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_5867::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_d00c::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_7f0f::__hash((*unique_ptr_5867::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_7f0f::__ptr(
                            unique_ptr_5867::get(&raw const h) as *mut __hash_node_base_7f0f
                        );
                    }
                } else {
                    (*unique_ptr_5867::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_5867::get(&raw const h) as *mut __hash_node_base_7f0f;
                }
                nd = unique_ptr_5867::release(&raw mut h) as *mut __hash_node_base_7f0f;
                // increment size
                let p_1 = __hash_table_458e::size((*this).this_);
                *p_1 = (*p_1).wrapping_add(1);
                inserted = true;
            }
        }
        pair_e91c::new_b70a(__hash_iterator_e46a::new(nd), inserted)
    }
}

impl __hash_table_87be___emplace_unique_4ef4_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string_view,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_string_view_ref,
        __args2_4: *mut tuple_BindingInfo_ref,
    ) -> pair_bfe9 {
        let hash: usize = (*__hash_table_87be::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_87be::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_95dd>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_bb82::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_95dd::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_95dd::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_95dd::__hash(nd) == hash
                            && (*__hash_table_87be::key_eq((*this).this_))
                                .call(__hash_node_bf56::__get_value(__hash_node_base_95dd::__upcast(nd)), *__key)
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
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_87be::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_87be::max_load_factor((*this).this_)
                {
                    __hash_table_87be::__rehash_unique(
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
                let mut pn = *unique_ptr_bb82::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_95dd::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_9338::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_95dd::__ptr(unique_ptr_9338::get(&raw const h) as *mut __hash_node_base_95dd);
                    // fix up __bucket_list_
                    *unique_ptr_bb82::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_9338::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_bb82::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_95dd::__hash((*unique_ptr_9338::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_95dd::__ptr(
                            unique_ptr_9338::get(&raw const h) as *mut __hash_node_base_95dd
                        );
                    }
                } else {
                    (*unique_ptr_9338::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_9338::get(&raw const h) as *mut __hash_node_base_95dd;
                }
                nd = unique_ptr_9338::release(&raw mut h) as *mut __hash_node_base_95dd;
                // increment size
                let p_2 = __hash_table_87be::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_bfe9::new_ebb9(__hash_iterator_a5f8::new(nd), inserted)
    }
}

impl __hash_table_4fd5___emplace_unique_689c_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_u32_ref_08377,
        __args2_4: *mut tuple,
    ) -> pair_670a {
        let hash: usize = (*__hash_table_4fd5::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_4fd5::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_8948>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_9abb::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_8948::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8948::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_8948::__hash(nd) == hash
                            && (*__hash_table_4fd5::key_eq((*this).this_))
                                .call(*__hash_node_425e::__get_value(__hash_node_base_8948::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_4fd5::__construct_node_hash_1ffa(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_4fd5::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_4fd5::max_load_factor((*this).this_)
                {
                    __hash_table_4fd5::__rehash_unique(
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
                let mut pn = *unique_ptr_9abb::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_8948::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_a91a::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_8948::__ptr(unique_ptr_a91a::get(&raw const h) as *mut __hash_node_base_8948);
                    // fix up __bucket_list_
                    *unique_ptr_9abb::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_a91a::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_9abb::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_8948::__hash((*unique_ptr_a91a::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_8948::__ptr(
                            unique_ptr_a91a::get(&raw const h) as *mut __hash_node_base_8948
                        );
                    }
                } else {
                    (*unique_ptr_a91a::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_a91a::get(&raw const h) as *mut __hash_node_base_8948;
                }
                nd = unique_ptr_a91a::release(&raw mut h) as *mut __hash_node_base_8948;
                // increment size
                let p_2 = __hash_table_4fd5::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_670a::new_5caf(__hash_iterator_f035::new(nd), inserted)
    }
}

impl __hash_table_1623___emplace_unique_ccec_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_u32_ref_08377,
        __args2_4: *mut tuple,
    ) -> pair_1b66 {
        let hash: usize = (*__hash_table_1623::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_1623::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_da79>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_cc21::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_da79::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_da79::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_da79::__hash(nd) == hash
                            && (*__hash_table_1623::key_eq((*this).this_))
                                .call(__hash_node_b13c::__get_value(__hash_node_base_da79::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h =
                    __hash_table_1623::__construct_node_hash_5c68((*this).this_, hash, __args2, __args2_3, __args2_4);
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_1623::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_1623::max_load_factor((*this).this_)
                {
                    __hash_table_1623::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_1623::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_1623::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_1623::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_cc21::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_da79::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_dc03::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_da79::__ptr(unique_ptr_dc03::get(&raw const h) as *mut __hash_node_base_da79);
                    // fix up __bucket_list_
                    *unique_ptr_cc21::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_dc03::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_cc21::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_da79::__hash((*unique_ptr_dc03::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_da79::__ptr(
                            unique_ptr_dc03::get(&raw const h) as *mut __hash_node_base_da79
                        );
                    }
                } else {
                    (*unique_ptr_dc03::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_dc03::get(&raw const h) as *mut __hash_node_base_da79;
                }
                nd = unique_ptr_dc03::release(&raw mut h) as *mut __hash_node_base_da79;
                // increment size
                let p_2 = __hash_table_1623::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_1b66::new_5c8d(__hash_iterator_cd86::new(nd), inserted)
    }
}

impl __hash_table_6d31___emplace_unique_b220_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_u32_ref_08377,
        __args2_4: *mut tuple,
    ) -> pair_6d7b {
        let hash: usize = (*__hash_table_6d31::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_6d31::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_3bbe>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_cecc::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_3bbe::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_3bbe::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_3bbe::__hash(nd) == hash
                            && (*__hash_table_6d31::key_eq((*this).this_))
                                .call(*__hash_node_6bfd::__get_value(__hash_node_base_3bbe::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_6d31::__construct_node_hash_0a98(
                    (*this).this_,
                    hash,
                    *__args2,
                    *__args2_3,
                    *__args2_4,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_6d31::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_6d31::max_load_factor((*this).this_)
                {
                    __hash_table_6d31::__rehash_unique(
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
                let mut pn = *unique_ptr_cecc::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_3bbe::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_968b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_3bbe::__ptr(unique_ptr_968b::get(&raw const h) as *mut __hash_node_base_3bbe);
                    // fix up __bucket_list_
                    *unique_ptr_cecc::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_968b::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_cecc::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_3bbe::__hash((*unique_ptr_968b::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_3bbe::__ptr(
                            unique_ptr_968b::get(&raw const h) as *mut __hash_node_base_3bbe
                        );
                    }
                } else {
                    (*unique_ptr_968b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_968b::get(&raw const h) as *mut __hash_node_base_3bbe;
                }
                nd = unique_ptr_968b::release(&raw mut h) as *mut __hash_node_base_3bbe;
                // increment size
                let p_2 = __hash_table_6d31::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_6d7b::new_a2b8(__hash_iterator_beac::new(nd), inserted)
    }
}

impl __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_792 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut vector_Statement_ptr,
        __args2: *const *mut vector_Statement_ptr,
    ) -> pair_7346 {
        let hash: usize = (*__hash_table_ecbd::hash_function((*this).this_)).call(*__key);
        let mut bc = __hash_table_ecbd::bucket_count((*this).this_);
        let mut inserted: bool = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base_b30a>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                nd = *unique_ptr_1ee2::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if !nd.is_null() {
                    nd = (*nd).__next_;
                    while !nd.is_null()
                        && (__hash_node_base_b30a::__hash(nd) == hash
                            || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b30a::__hash(nd), bc) == chash)
                    {
                        if __hash_node_base_b30a::__hash(nd) == hash
                            && (*__hash_table_ecbd::key_eq((*this).this_))
                                .call(*__hash_node_5706::__get_value(__hash_node_base_b30a::__upcast(nd)), *__key)
                        {
                            break '__done;
                        }
                        nd = (*nd).__next_;
                    }
                }
            }
            {
                let mut h = __hash_table_ecbd::__construct_node_hash_vector_Statement_ptr_ptr_ref(
                    (*this).this_,
                    hash,
                    *__args2,
                );
                let ___h = rt::guard(&raw mut h);
                if (*__hash_table_ecbd::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *__hash_table_ecbd::max_load_factor((*this).this_)
                {
                    __hash_table_ecbd::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__Cr___is_hash_power2_usize_fbbcd(bc) as usize).max(
                            rt::f32_to_usize(__math_ceil_f32_c1fa4(
                                (*__hash_table_ecbd::size((*this).this_)).wrapping_add(1) as f32
                                    / *__hash_table_ecbd::max_load_factor((*this).this_),
                            )),
                        ),
                    );
                    bc = __hash_table_ecbd::bucket_count((*this).this_);
                    chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *unique_ptr_1ee2::op_index(&raw const (*(*this).this_).__bucket_list_, chash);
                if pn.is_null() {
                    pn = __hash_node_base_b30a::__ptr(&raw mut (*(*this).this_).__first_node_);
                    (*unique_ptr_523b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ =
                        __hash_node_base_b30a::__ptr(unique_ptr_523b::get(&raw const h) as *mut __hash_node_base_b30a);
                    // fix up __bucket_list_
                    *unique_ptr_1ee2::op_index(&raw const (*(*this).this_).__bucket_list_, chash) = pn;
                    if !(*unique_ptr_523b::op_arrow(&raw const h)).base.__next_.is_null() {
                        *unique_ptr_1ee2::op_index(
                            &raw const (*(*this).this_).__bucket_list_,
                            __Cr___constrain_hash_usize_usize_de357(
                                __hash_node_base_b30a::__hash((*unique_ptr_523b::op_arrow(&raw const h)).base.__next_),
                                bc,
                            ),
                        ) = __hash_node_base_b30a::__ptr(
                            unique_ptr_523b::get(&raw const h) as *mut __hash_node_base_b30a
                        );
                    }
                } else {
                    (*unique_ptr_523b::op_arrow(&raw const h)).base.__next_ = (*pn).__next_;
                    (*pn).__next_ = unique_ptr_523b::get(&raw const h) as *mut __hash_node_base_b30a;
                }
                nd = unique_ptr_523b::release(&raw mut h) as *mut __hash_node_base_b30a;
                // increment size
                let p_2 = __hash_table_ecbd::size((*this).this_);
                *p_2 = (*p_2).wrapping_add(1);
                inserted = true;
            }
        }
        pair_7346::new_29ff(__hash_iterator_e875::new(nd), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_4fd5___emplace_unique_689c_Lambda_841 {
    pub this_: *mut __hash_table_4fd5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_6d31___emplace_unique_b220_Lambda_841 {
    pub this_: *mut __hash_table_6d31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_ecbd___emplace_unique_vector_Statement_ptr_ptr_ref_Lambda_841 {
    pub this_: *mut __hash_table_ecbd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_87be___emplace_unique_4ef4_Lambda_841 {
    pub this_: *mut __hash_table_87be,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_458e___emplace_unique_58a3_Lambda_841 {
    pub this_: *mut __hash_table_458e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_fb29___emplace_unique_Identifier_ptr_ref_Lambda_841 {
    pub this_: *mut __hash_table_fb29,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_Statement_ptr_1078___emplace_unique_Statement_ptr_ref_Lambda_841 {
    pub this_: *mut __hash_table_Statement_ptr_1078,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_table_1623___emplace_unique_ccec_Lambda_841 {
    pub this_: *mut __hash_table_1623,
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash_1(this, __n); }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_bb7c::size_const(unique_ptr_4b8f::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_e9db::size_const(unique_ptr_692f::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_2f14::size_const(unique_ptr_d00c::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_3537::size_const(unique_ptr_bb82::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_b972::size_const(unique_ptr_9abb::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_287b::size_const(unique_ptr_cc21::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator_3443::size_const(unique_ptr_1ee2::get_deleter_const(
            &raw const (*this).__bucket_list_,
        ))
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_const_Identifier_ptr_void_ptr) {
        let alloc_: *mut allocator_2a07 = Self::__node_alloc(this);
        allocator_traits_5bd5::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_Statement_ptr_void_ptr) {
        let alloc_: *mut allocator_a2b0 = Self::__node_alloc(this);
        allocator_traits_1b6b::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_2135) {
        let alloc_: *mut allocator_e982 = Self::__node_alloc(this);
        allocator_traits_5da0::destroy_pair_const_string_Action_0(*alloc_, __hash_node_2135::__get_value(__nd));
        __destroy_at_1cd0(__nd);
        allocator_traits_5da0::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_bf56) {
        let alloc_: *mut allocator_5b20 = Self::__node_alloc(this);
        allocator_traits_d695::destroy_82ee(*alloc_, __hash_node_bf56::__get_value(__nd));
        __destroy_at_fd00(__nd);
        allocator_traits_d695::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_425e) {
        let alloc_: *mut allocator_a261 = Self::__node_alloc(this);
        allocator_traits_5772::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_b13c) {
        let alloc_: *mut allocator_62ed = Self::__node_alloc(this);
        allocator_traits_4ca0::destroy_pair_const_u32_vector_usize_0(*alloc_, __hash_node_b13c::__get_value(__nd));
        __destroy_at_d0a1(__nd);
        allocator_traits_4ca0::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut __hash_node_5706) {
        let alloc_: *mut allocator_2a91 = Self::__node_alloc(this);
        allocator_traits_4836::deallocate(alloc_, __nd, 1);
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_022f) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_022f::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_04d4) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_04d4::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_7f0f) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_7f0f::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_95dd) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_95dd::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_8948) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_8948::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_da79) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_da79::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn __deallocate_node_list(this: *mut Self, mut __np: *mut __hash_node_base_b30a) {
        while !__np.is_null() {
            let next = (*__np).__next_;
            Self::__deallocate_node(this, __hash_node_base_b30a::__upcast(__np));
            __np = next;
        }
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_4b8f::new_8aa3(),
            __first_node_: __hash_node_base_022f::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_692f::new_20b9(),
            __first_node_: __hash_node_base_04d4::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_d00c::new_2706(),
            __first_node_: __hash_node_base_7f0f::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_3a30::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_7fdb::new();
        this
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_bb82::new_b817(),
            __first_node_: __hash_node_base_95dd::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_string_view_de01::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_string_view_6a73::new();
        this
    }
}

impl __hash_table_4fd5 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_9abb::new_fa83(),
            __first_node_: __hash_node_base_8948::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_u32_1154::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_u32_99e5::new();
        this
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            __bucket_list_: unique_ptr_cc21::new_3703(),
            __first_node_: __hash_node_base_da79::new(),
            __size_: 0,
            __max_load_factor_: 0.0,
        };
        _ = __unordered_map_hasher_u32_1d84::new();
        this.__max_load_factor_ = 1.0;
        _ = __unordered_map_equal_u32_6d13::new();
        this
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __bucket_list_: unique_ptr_1ee2::new_3620(),
            __first_node_: __hash_node_base_b30a::new(),
            __size_: 0,
            __max_load_factor_: 1.0,
        }
    }
}

impl __hash_table_fb29 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_4b8f::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_Statement_ptr_1078 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_692f::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_458e {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_d00c::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_87be {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_bb82::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_4fd5 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_9abb::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_1623 {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_cc21::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_ecbd {
    pub unsafe fn dtor(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node_.__next_);
        unique_ptr_1ee2::dtor(&raw mut (*this).__bucket_list_);
    }
}

impl __hash_table_458e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_e46a {
        __hash_iterator_e46a::new(std::ptr::null_mut::<__hash_node_base_7f0f>())
    }
}

impl __hash_table_87be {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator_a5f8 {
        __hash_iterator_a5f8::new(std::ptr::null_mut::<__hash_node_base_95dd>())
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_ae57 {
        __hash_const_iterator_ae57::new___hash_node_base_022f_ptr(std::ptr::null_mut::<__hash_node_base_022f>())
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_b285 {
        __hash_const_iterator_b285::new___hash_node_base_04d4_ptr(std::ptr::null_mut::<__hash_node_base_04d4>())
    }
}

impl __hash_table_1623 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_4c8f {
        __hash_const_iterator_4c8f::new(std::ptr::null_mut::<__hash_node_base_da79>())
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_const_iterator_6210 {
        __hash_const_iterator_6210::new___hash_node_base_b30a_ptr(std::ptr::null_mut::<__hash_node_base_b30a>())
    }
}

impl __hash_table_fb29 {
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

impl __hash_table_Statement_ptr_1078 {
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

impl __hash_table_458e {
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

impl __hash_table_87be {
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

impl __hash_table_4fd5 {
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

impl __hash_table_1623 {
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

impl __hash_table_ecbd {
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

impl __hash_table_fb29 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_339c =
            __bucket_list_deallocator_bb7c::__alloc(unique_ptr_4b8f::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_4b8f::reset_44d1(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_ebc2::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_022f>()
            },
        );
        *__bucket_list_deallocator_bb7c::size(unique_ptr_4b8f::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_4b8f::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_022f>();
        }
        let mut pp = __hash_node_base_022f::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_022f::__hash(cp), __bucket_count);
        *unique_ptr_4b8f::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_022f::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_4b8f::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_4b8f::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_4b8f::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_4b8f::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_Statement_ptr_1078 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_ce58 =
            __bucket_list_deallocator_e9db::__alloc(unique_ptr_692f::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_692f::reset_2d82(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_9c10::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_04d4>()
            },
        );
        *__bucket_list_deallocator_e9db::size(unique_ptr_692f::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_692f::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_04d4>();
        }
        let mut pp = __hash_node_base_04d4::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_04d4::__hash(cp), __bucket_count);
        *unique_ptr_692f::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_04d4::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_692f::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_692f::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_692f::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_692f::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_458e {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_9f25 =
            __bucket_list_deallocator_2f14::__alloc(unique_ptr_d00c::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_d00c::reset_c6ba(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_66f4::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_7f0f>()
            },
        );
        *__bucket_list_deallocator_2f14::size(unique_ptr_d00c::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_d00c::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_7f0f>();
        }
        let mut pp = __hash_node_base_7f0f::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_7f0f::__hash(cp), __bucket_count);
        *unique_ptr_d00c::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_7f0f::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_d00c::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_d00c::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_d00c::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_d00c::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_87be {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_437f =
            __bucket_list_deallocator_3537::__alloc(unique_ptr_bb82::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_bb82::reset_d1c0(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_0642::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_95dd>()
            },
        );
        *__bucket_list_deallocator_3537::size(unique_ptr_bb82::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_bb82::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_95dd>();
        }
        let mut pp = __hash_node_base_95dd::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_95dd::__hash(cp), __bucket_count);
        *unique_ptr_bb82::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_95dd::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_bb82::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_bb82::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_bb82::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_bb82::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_4fd5 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_53bf =
            __bucket_list_deallocator_b972::__alloc(unique_ptr_9abb::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_9abb::reset_5b76(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_d059::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_8948>()
            },
        );
        *__bucket_list_deallocator_b972::size(unique_ptr_9abb::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_9abb::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_8948>();
        }
        let mut pp = __hash_node_base_8948::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8948::__hash(cp), __bucket_count);
        *unique_ptr_9abb::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_8948::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_9abb::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_9abb::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_9abb::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_9abb::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_1623 {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_9f38 =
            __bucket_list_deallocator_287b::__alloc(unique_ptr_cc21::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_cc21::reset_1b68(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_74c2::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_da79>()
            },
        );
        *__bucket_list_deallocator_287b::size(unique_ptr_cc21::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_cc21::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_da79>();
        }
        let mut pp = __hash_node_base_da79::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_da79::__hash(cp), __bucket_count);
        *unique_ptr_cc21::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_da79::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_cc21::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_cc21::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_cc21::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_cc21::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_ecbd {
    pub unsafe fn __do_rehash_1(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc: *mut allocator_d109 =
            __bucket_list_deallocator_3443::__alloc(unique_ptr_1ee2::get_deleter(&raw mut (*this).__bucket_list_));
        unique_ptr_1ee2::reset_141c(
            &raw mut (*this).__bucket_list_,
            if __bucket_count > 0 {
                allocator_traits_6470::allocate(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base_b30a>()
            },
        );
        *__bucket_list_deallocator_3443::size(unique_ptr_1ee2::get_deleter(&raw mut (*this).__bucket_list_)) =
            __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *unique_ptr_1ee2::op_index(&raw const (*this).__bucket_list_, __i) =
                std::ptr::null_mut::<__hash_node_base_b30a>();
        }
        let mut pp = __hash_node_base_b30a::__ptr(&raw mut (*this).__first_node_);
        let mut cp = (*pp).__next_;
        if cp.is_null() {
            return;
        }
        let mut chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b30a::__hash(cp), __bucket_count);
        *unique_ptr_1ee2::op_index(&raw const (*this).__bucket_list_, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next_;
        while !cp.is_null() {
            chash = __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b30a::__hash(cp), __bucket_count);
            if chash == phash {
                pp = cp;
            } else if (*unique_ptr_1ee2::op_index(&raw const (*this).__bucket_list_, chash)).is_null() {
                *unique_ptr_1ee2::op_index(&raw const (*this).__bucket_list_, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next_ = (*np).__next_;
                (*np).__next_ = (**unique_ptr_1ee2::op_index(&raw const (*this).__bucket_list_, chash)).__next_;
                (**unique_ptr_1ee2::op_index(&raw const (*this).__bucket_list_, chash)).__next_ = cp;
            }
            cp = (*pp).__next_;
        }
    }
}

impl __hash_table_458e {
    pub unsafe fn find_string(this: *mut Self, __k: *const string) -> __hash_iterator_e46a {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_d00c::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_7f0f::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_7f0f::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_7f0f::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_2135::__get_value(__hash_node_base_7f0f::__upcast(nd)), __k)
                    {
                        return __hash_iterator_e46a::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_87be {
    pub unsafe fn find_string_view(this: *mut Self, __k: *const string_view) -> __hash_iterator_a5f8 {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash: usize = (*Self::hash_function(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_bb82::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (__hash_node_base_95dd::__hash(nd) == hash
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_95dd::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_95dd::__hash(nd) == hash
                        && (*Self::key_eq(this))
                            .call(__hash_node_bf56::__get_value(__hash_node_base_95dd::__upcast(nd)), *__k)
                    {
                        return __hash_iterator_a5f8::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_fb29 {
    pub unsafe fn find_const_Identifier_ptr(
        this: *const Self,
        __k: *const *const Identifier,
    ) -> __hash_const_iterator_ae57 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_4b8f::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_022f::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_022f::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_022f::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call(
                            *__hash_node_const_Identifier_ptr_void_ptr::__get_value(__hash_node_base_022f::__upcast(
                                nd,
                            )),
                            *__k,
                        )
                    {
                        return __hash_const_iterator_ae57::new___hash_node_base_022f_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_Statement_ptr_1078 {
    pub unsafe fn find_Statement_ptr(this: *const Self, __k: *const *mut Statement) -> __hash_const_iterator_b285 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_692f::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_04d4::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_04d4::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_04d4::__hash(nd) == hash
                        && (*Self::key_eq_const(this)).call(
                            *__hash_node_Statement_ptr_void_ptr::__get_value(__hash_node_base_04d4::__upcast(nd)),
                            *__k,
                        )
                    {
                        return __hash_const_iterator_b285::new___hash_node_base_04d4_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_1623 {
    pub unsafe fn find_u32(this: *const Self, __k: *const u32) -> __hash_const_iterator_4c8f {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_cc21::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_da79::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_da79::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_da79::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(__hash_node_b13c::__get_value(__hash_node_base_da79::__upcast(nd)), *__k)
                    {
                        return __hash_const_iterator_4c8f::new(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_ecbd {
    pub unsafe fn find_vector_Statement_ptr_ptr(
        this: *const Self,
        __k: *const *mut vector_Statement_ptr,
    ) -> __hash_const_iterator_6210 {
        let bc = Self::bucket_count(this);
        if bc != 0 && Self::size_const(this) != 0 {
            let hash: usize = (*Self::hash_function_const(this)).call(*__k);
            let chash = __Cr___constrain_hash_usize_usize_de357(hash, bc);
            let mut nd = *unique_ptr_1ee2::op_index(&raw const (*this).__bucket_list_, chash);
            if !nd.is_null() {
                nd = (*nd).__next_;
                while !nd.is_null()
                    && (hash == __hash_node_base_b30a::__hash(nd)
                        || __Cr___constrain_hash_usize_usize_de357(__hash_node_base_b30a::__hash(nd), bc) == chash)
                {
                    if __hash_node_base_b30a::__hash(nd) == hash
                        && (*Self::key_eq_const(this))
                            .call(*__hash_node_5706::__get_value(__hash_node_base_b30a::__upcast(nd)), *__k)
                    {
                        return __hash_const_iterator_6210::new___hash_node_base_b30a_ptr(nd);
                    }
                    nd = (*nd).__next_;
                }
            }
        }
        Self::end(this)
    }
}

impl __hash_table_fb29 {
    pub unsafe fn __construct_node_hash_Identifier_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *const Identifier,
    ) -> unique_ptr_63d1 {
        let na: *mut allocator_2a07 = Self::__node_alloc(this);
        let mut h = unique_ptr_63d1::new_af38(
            allocator_traits_5bd5::allocate(na, 1),
            __hash_node_destructor_d7b8::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_760e(unique_ptr_63d1::op_deref_0032(&raw const h), __hash, *na, __args);
        (*unique_ptr_63d1::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_Statement_ptr_1078 {
    pub unsafe fn __construct_node_hash_Statement_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *mut Statement,
    ) -> unique_ptr_9e5e {
        let na: *mut allocator_a2b0 = Self::__node_alloc(this);
        let mut h = unique_ptr_9e5e::new_b20e(
            allocator_traits_1b6b::allocate(na, 1),
            __hash_node_destructor_5682::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e5b1(unique_ptr_9e5e::op_deref_f908(&raw const h), __hash, *na, __args);
        (*unique_ptr_9e5e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_458e {
    pub unsafe fn __construct_node_hash_cd46(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args_4: *mut tuple,
    ) -> unique_ptr_5867 {
        let na: *mut allocator_e982 = Self::__node_alloc(this);
        let mut h = unique_ptr_5867::new_6516(
            allocator_traits_5da0::allocate(na, 1),
            __hash_node_destructor_76f7::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_de88(unique_ptr_5867::op_deref_3b87(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_5867::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_87be {
    pub unsafe fn __construct_node_hash_660b(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut tuple_string_view_ref,
        __args_4: *mut tuple_BindingInfo_ref,
    ) -> unique_ptr_9338 {
        let na: *mut allocator_5b20 = Self::__node_alloc(this);
        let mut h = unique_ptr_9338::new_f895(
            allocator_traits_d695::allocate(na, 1),
            __hash_node_destructor_d647::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1293(unique_ptr_9338::op_deref_ae2e(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_9338::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_4fd5 {
    pub unsafe fn __construct_node_hash_1ffa(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_u32_ref_08377,
        __args_4: tuple,
    ) -> unique_ptr_a91a {
        let na: *mut allocator_a261 = Self::__node_alloc(this);
        let mut h = unique_ptr_a91a::new_410b(
            allocator_traits_5772::allocate(na, 1),
            __hash_node_destructor_b018::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9dbe(unique_ptr_a91a::op_deref_dd71(&raw const h), __hash, *na, __args, __args_3, __args_4);
        (*unique_ptr_a91a::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_1623 {
    pub unsafe fn __construct_node_hash_5c68(
        this: *mut Self,
        __hash: usize,
        __args: *const piecewise_construct_t,
        __args_3: *mut __Cr_tuple_u32_ref_08377,
        __args_4: *mut tuple,
    ) -> unique_ptr_dc03 {
        let na: *mut allocator_62ed = Self::__node_alloc(this);
        let mut h = unique_ptr_dc03::new_044b(
            allocator_traits_4ca0::allocate(na, 1),
            __hash_node_destructor_4c6e::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_db1c(unique_ptr_dc03::op_deref_13e4(&raw const h), __hash, *na, *__args, *__args_3, *__args_4);
        (*unique_ptr_dc03::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_6d31 {
    pub unsafe fn __construct_node_hash_0a98(
        this: *mut Self,
        __hash: usize,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_u32_ref_08377,
        __args_4: tuple,
    ) -> unique_ptr_968b {
        let na: *mut allocator_be7e = Self::__node_alloc(this);
        let mut h = unique_ptr_968b::new_9fd5(
            allocator_traits_11bf::allocate(na, 1),
            __hash_node_destructor_041f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c7a9(unique_ptr_968b::op_deref_fa04(&raw const h), __hash, *na, __args, __args_3, __args_4);
        (*unique_ptr_968b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_ecbd {
    pub unsafe fn __construct_node_hash_vector_Statement_ptr_ptr_ref(
        this: *mut Self,
        __hash: usize,
        __args: *mut vector_Statement_ptr,
    ) -> unique_ptr_523b {
        let na: *mut allocator_2a91 = Self::__node_alloc(this);
        let mut h = unique_ptr_523b::new_4774(
            allocator_traits_4836::allocate(na, 1),
            __hash_node_destructor_05f0::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_3a4b(unique_ptr_523b::op_deref_bf31(&raw const h), __hash, *na, __args);
        (*unique_ptr_523b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __hash_table_fb29 {
    #[inline]
    pub unsafe fn __count_unique_const_Identifier_ptr(this: *const Self, __k: *const *const Identifier) -> usize {
        op_ne___hash_const_iterator_ae57_ref(Self::find_const_Identifier_ptr(this, __k), Self::end(this)) as usize
    }
}

impl __hash_table_Statement_ptr_1078 {
    #[inline]
    pub unsafe fn __count_unique_Statement_ptr(this: *const Self, __k: *const *mut Statement) -> usize {
        op_ne___hash_const_iterator_b285_ref(Self::find_Statement_ptr(this, __k), Self::end(this)) as usize
    }
}

impl __hash_table_ecbd {
    #[inline]
    pub unsafe fn __count_unique_vector_Statement_ptr_ptr(
        this: *const Self,
        __k: *const *mut vector_Statement_ptr,
    ) -> usize {
        op_ne(Self::find_vector_Statement_ptr_ptr(this, __k), Self::end(this)) as usize
    }
}
