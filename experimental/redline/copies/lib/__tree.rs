// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_07da, allocator_2146, allocator_2a65, allocator_4725, allocator_66a9, allocator_6a3b, allocator_ae49,
    allocator_e372,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_20be, allocator_traits_6708, allocator_traits_6a76, allocator_traits_6ed0, allocator_traits_d823,
    allocator_traits_df7d, allocator_traits_e724, allocator_traits_f528,
};
use crate::experimental::redline::copies::lib::__memory::construct_at::{
    __construct_at_2c8e, __construct_at_32ea, __construct_at_3f03, __construct_at_6b37, __construct_at_7555,
    __construct_at_7c7e, __construct_at_92eb, __construct_at_ae4a, __construct_at_c921, __construct_at_df3a,
    __construct_at_ede0,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_099b, __static_fancy_pointer_cast_1bd5, __static_fancy_pointer_cast_3221,
    __static_fancy_pointer_cast_4166, __static_fancy_pointer_cast_474f, __static_fancy_pointer_cast_4dd7,
    __static_fancy_pointer_cast_58e9, __static_fancy_pointer_cast_5b9a, __static_fancy_pointer_cast_68f7,
    __static_fancy_pointer_cast_6b6c, __static_fancy_pointer_cast_74b6, __static_fancy_pointer_cast_77ae,
    __static_fancy_pointer_cast_8965, __static_fancy_pointer_cast_8985, __static_fancy_pointer_cast_8db5,
    __static_fancy_pointer_cast_8e24, __static_fancy_pointer_cast_91cb, __static_fancy_pointer_cast_9252,
    __static_fancy_pointer_cast_92c5, __static_fancy_pointer_cast_94b0, __static_fancy_pointer_cast_9b84,
    __static_fancy_pointer_cast_a9da, __static_fancy_pointer_cast_aa36, __static_fancy_pointer_cast_ac2b,
    __static_fancy_pointer_cast_b919, __static_fancy_pointer_cast_d463, __static_fancy_pointer_cast_d677,
    __static_fancy_pointer_cast_dc8b, __static_fancy_pointer_cast_dfcc, __static_fancy_pointer_cast_ed39,
    __static_fancy_pointer_cast_fa24, __static_fancy_pointer_cast_fca6, pointer_traits_17cc, pointer_traits_5248,
    pointer_traits_pair_const_string_vector_Hit_ptr, pointer_traits_pair_const_string_view_i32_ptr,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    unique_ptr_4fde, unique_ptr_67ba, unique_ptr_6a19, unique_ptr_75e2, unique_ptr_a730, unique_ptr_b877,
    unique_ptr_c19f, unique_ptr_f24d,
};
use crate::experimental::redline::copies::lib::__type_traits::make_transparent::{
    __as_transparent_string_08dd, __as_transparent_string_1365, __as_transparent_string_3afe,
    __as_transparent_string_a7bb, __as_transparent_string_fdaf, __as_transparent_string_fee6,
    __as_transparent_string_less_0, __as_transparent_string_view_f84d, __as_transparent_usize_6959,
    __as_transparent_usize_da84,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_string_Entry_2a43b, __Cr_pair_const_string_Entry_90ce0, __Cr_pair_const_string_Entry_cdd78,
    pair_0046, pair_2ecd, pair_30e2, pair_38d9, pair_8f3a, pair_c313, pair_const_string_map_string_usize,
    pair_const_string_vector_Hit, pair_const_string_view_i32, pair_const_usize_SignatureInfo, pair_d699, pair_de78,
};
use crate::experimental::redline::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_string_Lambda_049c, __try_key_extraction_string_Lambda_3a1c,
    __try_key_extraction_string_Lambda_6aa9, __try_key_extraction_string_Lambda_d30b,
    __try_key_extraction_string_Lambda_d530, __try_key_extraction_string_Lambda_ed1b,
    __try_key_extraction_string_Lambda_f264, __try_key_extraction_string_view_6f77,
    __try_key_extraction_u32_Lambda_Lambda_u32_ref, __try_key_extraction_usize_Lambda_742a,
    __try_key_extraction_usize_Lambda_c1dc,
};
use crate::experimental::redline::copies::lib::map::{
    __lazy_synth_three_way_comparator_0148, __lazy_synth_three_way_comparator_29f2,
    __lazy_synth_three_way_comparator_38a0, __lazy_synth_three_way_comparator_3d94,
    __lazy_synth_three_way_comparator_4590, __lazy_synth_three_way_comparator_597a,
    __lazy_synth_three_way_comparator_8996, __lazy_synth_three_way_comparator_a0d3,
    __lazy_synth_three_way_comparator_e9bd, __map_value_compare_string_3c3c, __map_value_compare_string_3eb0,
    __map_value_compare_string_eea0, __map_value_compare_string_f310, __map_value_compare_string_fbc7,
    __map_value_compare_string_view_a81d, __map_value_compare_usize_e81b, __map_value_compare_usize_f128,
};
use crate::experimental::redline::copies::lib::tuple::tuple_string_view_ref;
use crate::experimental::redline::core_::selection::{
    SelectorRegistry_Generator_Entry, SelectorRegistry_Mutator_Entry, SelectorRegistry_const_Program_Entry,
};
use crate::lib::__functional::operations::less;
use crate::lib::__memory::allocator::{allocator_3c13, allocator___tree_node_string_void_ptr};
use crate::lib::__memory::allocator_traits::{allocator_traits_5304, allocator_traits_eb5f};
use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_b863, __static_fancy_pointer_cast_c4f8,
    pointer_traits_ee1e,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_23fa, unique_ptr_473f};
use crate::lib::__tree::{
    __tree_6eee, __tree_balance_after_insert___tree_node_base_void_ptr_ptr, __tree_const_iterator_4a92,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_98de, __tree_iterator_string_d3f1,
    __tree_max___tree_node_base_void_ptr_ptr, __tree_next_iter_70f5, __tree_node_7f6d, __tree_node_base_void_ptr,
    __tree_node_destructor_de30, __tree_node_destructor_ed72, __tree_node_string_void_ptr,
};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::lazy_synth_three_way_comparator::__lazy_synth_three_way_comparator_less_string_string;
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_44d5, pair_4f21, pair_552f, pair_const_string_string};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::{__lazy_synth_three_way_comparator_91ce, __map_value_compare_string_d2b3};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple, tuple_usize_ref};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};
use crate::src::copies::lib::__memory::allocator::allocator___tree_node_u32_void_ptr;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_f64e;
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_07b7, __static_fancy_pointer_cast_3c9d, __static_fancy_pointer_cast_3ff5,
    __static_fancy_pointer_cast_484e, __static_fancy_pointer_cast_519b, __static_fancy_pointer_cast_6ef7,
    __static_fancy_pointer_cast_7c49, __static_fancy_pointer_cast_908c, __static_fancy_pointer_cast_c94d,
    __static_fancy_pointer_cast_fde3, pointer_traits_08fd,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_7285;
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_663f, __tree_node_destructor_7eb3, __tree_node_u32_void_ptr,
    __tree_u32_less_u32_allocator_u32,
};
use crate::src::copies::lib::__utility::pair::pair_const_usize_vector_usize;
use crate::src::copies::lib::tuple::__Cr_tuple_usize_ref_70780;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_3dba {
    pub base: __tree_node_base_void_ptr,
    pub __value_: __Cr_pair_const_string_Entry_2a43b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_a8e6 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: __Cr_pair_const_string_Entry_cdd78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_39d4 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: __Cr_pair_const_string_Entry_90ce0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_baff {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_map_string_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_2050 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_vector_Hit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_f73e {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_view_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_87f1 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_usize_SignatureInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_2f8d {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_usize_vector_usize,
}

impl __tree_node_3dba {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_pair_const_string_Entry_2a43b { &raw mut (*this).__value_ }
}

impl __tree_node_a8e6 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_pair_const_string_Entry_cdd78 { &raw mut (*this).__value_ }
}

impl __tree_node_39d4 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_pair_const_string_Entry_90ce0 { &raw mut (*this).__value_ }
}

impl __tree_node_baff {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_map_string_usize { &raw mut (*this).__value_ }
}

impl __tree_node_2050 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_vector_Hit { &raw mut (*this).__value_ }
}

impl __tree_node_f73e {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_view_i32 { &raw mut (*this).__value_ }
}

impl __tree_node_87f1 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_usize_SignatureInfo { &raw mut (*this).__value_ }
}

impl __tree_node_2f8d {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_usize_vector_usize { &raw mut (*this).__value_ }
}

impl __tree_node_3dba {
    #[inline]
    pub unsafe fn ctor_1467(
        this: *mut Self,
        __na: allocator_4725,
        __args: *mut string,
        __args_3: *mut SelectorRegistry_const_Program_Entry,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_e724::construct_bbdb(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_a8e6 {
    #[inline]
    pub unsafe fn ctor_25c3(
        this: *mut Self,
        __na: allocator_6a3b,
        __args: *mut string,
        __args_3: *mut SelectorRegistry_Generator_Entry,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_d823::construct_e90f(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_39d4 {
    #[inline]
    pub unsafe fn ctor_c37a(
        this: *mut Self,
        __na: allocator_2a65,
        __args: *mut string,
        __args_3: *mut SelectorRegistry_Mutator_Entry,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_6a76::construct_fcc4(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_baff {
    #[inline]
    pub unsafe fn ctor_4615(
        this: *mut Self,
        __na: allocator_2146,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_df7d::construct_bc3f(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_7f6d {
    #[inline]
    pub unsafe fn ctor_5143(
        this: *mut Self,
        __na: allocator_3c13,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_7c4f5,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_eb5f::construct_5495(__na, Self::__Cr___get_value_2260e(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_2050 {
    #[inline]
    pub unsafe fn ctor_6e4a(
        this: *mut Self,
        __na: allocator_e372,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_20be::construct_308c(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_f73e {
    #[inline]
    pub unsafe fn ctor_49cc(
        this: *mut Self,
        __na: allocator_ae49,
        __args: piecewise_construct_t,
        __args_3: tuple_string_view_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_f528::construct_e232(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_87f1 {
    #[inline]
    pub unsafe fn ctor_8e0e(
        this: *mut Self,
        __na: allocator_07da,
        __args: piecewise_construct_t,
        __args_3: tuple_usize_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_6ed0::construct_b06a(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_2f8d {
    #[inline]
    pub unsafe fn ctor_8c3b(
        this: *mut Self,
        __na: allocator_66a9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_usize_ref_70780,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_6708::construct_a58f(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn ctor_8441(this: *mut Self, __na: allocator___tree_node_string_void_ptr, __args: string_view) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_5304::construct_string_string_view_ref_0(__na, Self::__Cr___get_value_b1d25(this), __args);
    }
}

impl __tree_node_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_4d95(this: *mut Self, __na: allocator___tree_node_u32_void_ptr, __args: u32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_f64e::__Cr_construct_u32_u32_ref_0_allocator___tree_node_u32_void_ptr_ref_u32_ptr__41ff9(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_2710 {
    pub __na_: *mut allocator_4725,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_c2d7 {
    pub __na_: *mut allocator_6a3b,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_50ad {
    pub __na_: *mut allocator_2a65,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_9eae {
    pub __na_: *mut allocator_2146,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_1962 {
    pub __na_: *mut allocator_e372,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_60b2 {
    pub __na_: *mut allocator_ae49,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_d0ff {
    pub __na_: *mut allocator_07da,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_aefc {
    pub __na_: *mut allocator_66a9,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_2710 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_4725, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_c2d7 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_6a3b, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_50ad {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_2a65, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_9eae {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_2146, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_1962 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e372, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_60b2 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ae49, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_d0ff {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_07da, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_aefc {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_66a9, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_2710 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_3dba) {
        if (*this).__value_constructed {
            allocator_traits_e724::destroy_pair_const_string_Entry_0(
                *(*this).__na_,
                __tree_node_3dba::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_e724::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_c2d7 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_a8e6) {
        if (*this).__value_constructed {
            allocator_traits_d823::destroy_pair_const_string_Entry_0(
                *(*this).__na_,
                __tree_node_a8e6::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_d823::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_50ad {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_39d4) {
        if (*this).__value_constructed {
            allocator_traits_6a76::destroy_pair_const_string_Entry_0(
                *(*this).__na_,
                __tree_node_39d4::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_6a76::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_9eae {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_baff) {
        if (*this).__value_constructed {
            allocator_traits_df7d::destroy_695d(*(*this).__na_, __tree_node_baff::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_df7d::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_1962 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_2050) {
        if (*this).__value_constructed {
            allocator_traits_20be::destroy_pair_const_string_vector_Hit_0(
                *(*this).__na_,
                __tree_node_2050::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_20be::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_60b2 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_f73e) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_f528::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_d0ff {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_87f1) {
        if (*this).__value_constructed {
            allocator_traits_6ed0::destroy_pair_const_usize_SignatureInfo_0(
                *(*this).__na_,
                __tree_node_87f1::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_6ed0::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_aefc {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_2f8d) {
        if (*this).__value_constructed {
            allocator_traits_6708::destroy_pair_const_usize_vector_usize_0(
                *(*this).__na_,
                __tree_node_2f8d::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_6708::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_3fdf {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_d14f {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_25f7 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_380e {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_60b0 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a6a2 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_7a8e {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a2c5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_60b0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_vector_Hit {
        __tree_node_2050::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_a6a2 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_view_i32 {
        __tree_node_f73e::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_7a8e {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_SignatureInfo {
        __tree_node_87f1::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_a2c5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_usize_vector_usize {
        __tree_node_2f8d::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_380e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_map_string_usize {
        pointer_traits_17cc::pointer_to(__tree_node_baff::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_60b0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_vector_Hit {
        pointer_traits_pair_const_string_vector_Hit_ptr::pointer_to(__tree_node_2050::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_a6a2 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_view_i32 {
        pointer_traits_pair_const_string_view_i32_ptr::pointer_to(__tree_node_f73e::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_7a8e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_SignatureInfo {
        pointer_traits_5248::pointer_to(__tree_node_87f1::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_a2c5 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_vector_usize {
        pointer_traits_08fd::pointer_to(__tree_node_2f8d::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_7a8e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_a2c5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_iterator_7a8e_ref(__x: __tree_iterator_7a8e, __y: __tree_iterator_7a8e) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_60b0, __y: __tree_iterator_60b0) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_eq___tree_iterator_a6a2_ref(__x: __tree_iterator_a6a2, __y: __tree_iterator_a6a2) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_a2c5_ref(__x: __tree_iterator_a2c5, __y: __tree_iterator_a2c5) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_iterator_7a8e_ref(__x: __tree_iterator_7a8e, __y: __tree_iterator_7a8e) -> bool {
    !op_eq___tree_iterator_7a8e_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_60b0, __y: __tree_iterator_60b0) -> bool { !op_eq(__x, __y) }

#[inline]
pub unsafe fn op_ne___tree_iterator_a2c5_ref(__x: __tree_iterator_a2c5, __y: __tree_iterator_a2c5) -> bool {
    !op_eq___tree_iterator_a2c5_ref(__x, __y)
}

impl __tree_iterator_3fdf {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_3dba) -> Self { Self { __ptr_: __static_fancy_pointer_cast_8965(__p) } }
}

impl __tree_iterator_d14f {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_a8e6) -> Self { Self { __ptr_: __static_fancy_pointer_cast_94b0(__p) } }
}

impl __tree_iterator_25f7 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_39d4) -> Self { Self { __ptr_: __static_fancy_pointer_cast_8db5(__p) } }
}

impl __tree_iterator_380e {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_baff) -> Self { Self { __ptr_: __static_fancy_pointer_cast_5b9a(__p) } }
}

impl __tree_iterator_60b0 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_2050) -> Self { Self { __ptr_: __static_fancy_pointer_cast_92c5(__p) } }
}

impl __tree_iterator_a6a2 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_f73e) -> Self { Self { __ptr_: __static_fancy_pointer_cast_74b6(__p) } }
}

impl __tree_iterator_7a8e {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_87f1) -> Self { Self { __ptr_: __static_fancy_pointer_cast_d677(__p) } }
}

impl __tree_iterator_a2c5 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_2f8d) -> Self { Self { __ptr_: __static_fancy_pointer_cast_91cb(__p) } }
}

impl __tree_iterator_60b0 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a6a2 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_7a8e {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a2c5 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_380e {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_baff {
        __static_fancy_pointer_cast_a9da((*this).__ptr_)
    }
}

impl __tree_iterator_60b0 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_2050 {
        __static_fancy_pointer_cast_77ae((*this).__ptr_)
    }
}

impl __tree_iterator_a6a2 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_f73e {
        __static_fancy_pointer_cast_dc8b((*this).__ptr_)
    }
}

impl __tree_iterator_7a8e {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_87f1 {
        __static_fancy_pointer_cast_9b84((*this).__ptr_)
    }
}

impl __tree_iterator_a2c5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_2f8d {
        __static_fancy_pointer_cast_b919((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_f121 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_0ef5 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_6f40 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_7675 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_f121 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_string_Entry_2a43b {
        __tree_node_3dba::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_0ef5 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_string_Entry_cdd78 {
        __tree_node_a8e6::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_6f40 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_string_Entry_90ce0 {
        __tree_node_39d4::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_7675 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_map_string_usize {
        __tree_node_baff::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_4a92 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_string {
        __tree_node_7f6d::__Cr___get_value_2260e(Self::__get_np(this))
    }
}

impl __tree_const_iterator_f121 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_0ef5 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_6f40 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_7675 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_4a92 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_663f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_7675_ref(
    __x: __tree_const_iterator_7675,
    __y: __tree_const_iterator_7675,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_6f40_ref(
    __x: __tree_const_iterator_6f40,
    __y: __tree_const_iterator_6f40,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_0ef5_ref(
    __x: __tree_const_iterator_0ef5,
    __y: __tree_const_iterator_0ef5,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_f121_ref(
    __x: __tree_const_iterator_f121,
    __y: __tree_const_iterator_f121,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_663f_ref(
    __x: __tree_const_iterator_663f,
    __y: __tree_const_iterator_663f,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_4a92_ref(
    __x: __tree_const_iterator_4a92,
    __y: __tree_const_iterator_4a92,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_7675_ref(
    __x: __tree_const_iterator_7675,
    __y: __tree_const_iterator_7675,
) -> bool {
    !op_eq___tree_const_iterator_7675_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_6f40_ref(
    __x: __tree_const_iterator_6f40,
    __y: __tree_const_iterator_6f40,
) -> bool {
    !op_eq___tree_const_iterator_6f40_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_0ef5_ref(
    __x: __tree_const_iterator_0ef5,
    __y: __tree_const_iterator_0ef5,
) -> bool {
    !op_eq___tree_const_iterator_0ef5_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_f121_ref(
    __x: __tree_const_iterator_f121,
    __y: __tree_const_iterator_f121,
) -> bool {
    !op_eq___tree_const_iterator_f121_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_663f_ref(
    __x: __tree_const_iterator_663f,
    __y: __tree_const_iterator_663f,
) -> bool {
    !op_eq___tree_const_iterator_663f_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_4a92_ref(
    __x: __tree_const_iterator_4a92,
    __y: __tree_const_iterator_4a92,
) -> bool {
    !op_eq___tree_const_iterator_4a92_ref(__x, __y)
}

impl __tree_const_iterator_f121 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_3dba) -> Self { Self { __ptr_: __static_fancy_pointer_cast_8965(__p) } }
}

impl __tree_const_iterator_0ef5 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_a8e6) -> Self { Self { __ptr_: __static_fancy_pointer_cast_94b0(__p) } }
}

impl __tree_const_iterator_6f40 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_39d4) -> Self { Self { __ptr_: __static_fancy_pointer_cast_8db5(__p) } }
}

impl __tree_const_iterator_4a92 {
    #[inline]
    pub unsafe fn __Cr_new___tree_node_7f6d_ptr_aa7e6(__p: *mut __tree_node_7f6d) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_3c9d(__p) }
    }
}

impl __tree_const_iterator_f121 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_0ef5 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_6f40 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_7675 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_end_node___tree_node_base_void_ptr_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_4a92 {
    #[inline]
    pub unsafe fn __Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_b0a9c(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_663f {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_f121 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_3dba {
        __static_fancy_pointer_cast_aa36((*this).__ptr_)
    }
}

impl __tree_const_iterator_0ef5 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_a8e6 {
        __static_fancy_pointer_cast_099b((*this).__ptr_)
    }
}

impl __tree_const_iterator_6f40 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_39d4 {
        __static_fancy_pointer_cast_3221((*this).__ptr_)
    }
}

impl __tree_const_iterator_7675 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_baff {
        __static_fancy_pointer_cast_a9da((*this).__ptr_)
    }
}

impl __tree_const_iterator_4a92 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_7f6d {
        __static_fancy_pointer_cast_07b7((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e6ef {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cc5a {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_056b {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8156 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3152 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6f32 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b6eb {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c2e5 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bf3c {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_less_allocator_string {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_4725 { this as *mut allocator_4725 }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_6a3b { this as *mut allocator_6a3b }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_2a65 { this as *mut allocator_2a65 }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_2146 { this as *mut allocator_2146 }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3c13 { this as *mut allocator_3c13 }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e372 { this as *mut allocator_e372 }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ae49 { this as *mut allocator_ae49 }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_07da { this as *mut allocator_07da }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_66a9 { this as *mut allocator_66a9 }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_string_void_ptr {
        this as *mut allocator___tree_node_string_void_ptr
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_3c3c {
        this as *mut __map_value_compare_string_3c3c
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_3eb0 {
        this as *mut __map_value_compare_string_3eb0
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_f310 {
        this as *mut __map_value_compare_string_f310
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_eea0 {
        this as *mut __map_value_compare_string_eea0
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_d2b3 {
        this as *mut __map_value_compare_string_d2b3
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_fbc7 {
        this as *mut __map_value_compare_string_fbc7
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_view_a81d {
        this as *mut __map_value_compare_string_view_a81d
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_usize_f128 {
        this as *mut __map_value_compare_usize_f128
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_usize_e81b {
        this as *mut __map_value_compare_usize_e81b
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less { this as *mut less }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_3dba {
        __static_fancy_pointer_cast_474f((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_a8e6 {
        __static_fancy_pointer_cast_9252((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_39d4 {
        __static_fancy_pointer_cast_8985((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_baff {
        __static_fancy_pointer_cast_d463((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_7f6d {
        __static_fancy_pointer_cast_fde3((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_2050 {
        __static_fancy_pointer_cast_4dd7((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_f73e {
        __static_fancy_pointer_cast_ac2b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_87f1 {
        __static_fancy_pointer_cast_ed39((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_2f8d {
        __static_fancy_pointer_cast_fa24((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_string_void_ptr {
        __static_fancy_pointer_cast_3ff5((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_3c3c) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_3eb0) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_f310) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_eea0) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_d2b3) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_fbc7) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_view_a81d) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_usize_f128) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_usize_e81b) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_7a8e {
        __tree_iterator_7a8e::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_a2c5 {
        __tree_iterator_a2c5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_f121 {
        __tree_const_iterator_f121::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_0ef5 {
        __tree_const_iterator_0ef5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_6f40 {
        __tree_const_iterator_6f40::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_7675 {
        __tree_const_iterator_7675::new((*this).__begin_node_)
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_4a92 {
        __tree_const_iterator_4a92::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_b0a9c(
            (*this).__begin_node_,
        )
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_663f {
        __tree_const_iterator_663f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_60b0 {
        __tree_iterator_60b0::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a6a2 {
        __tree_iterator_a6a2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_7a8e {
        __tree_iterator_7a8e::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a2c5 {
        __tree_iterator_a2c5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_string_d3f1 {
        __tree_iterator_string_d3f1::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_53ddf(Self::__end_node(
            this,
        ))
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_f121 {
        __tree_const_iterator_f121::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_0ef5 {
        __tree_const_iterator_0ef5::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_6f40 {
        __tree_const_iterator_6f40::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_7675 {
        __tree_const_iterator_7675::new(Self::__end_node_const(this))
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_4a92 {
        __tree_const_iterator_4a92::__Cr_new___tree_end_node___tree_node_base_void_ptr_ptr_p_b0a9c(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_663f {
        __tree_const_iterator_663f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__Cr___end_node_const_16383(this),
        )
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_const_Program_Entry,
    ) -> pair_30e2 {
        __try_key_extraction_string_Lambda_d530(
            __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1078 { this_: this },
            __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_Generator_Entry,
    ) -> pair_38d9 {
        __try_key_extraction_string_Lambda_d30b(
            __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1078 { this_: this },
            __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_Mutator_Entry,
    ) -> pair_0046 {
        __try_key_extraction_string_Lambda_3a1c(
            __tree_056b___emplace_unique_string_ref_Entry_Lambda_1078 { this_: this },
            __tree_056b___emplace_unique_string_ref_Entry_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn __emplace_unique_6ea8(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_8f3a {
        __try_key_extraction_string_Lambda_6aa9(
            __tree_8156___emplace_unique_6ea8_Lambda_1078 { this_: this },
            __tree_8156___emplace_unique_6ea8_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __emplace_unique_e49c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_049c(
            __tree_3152___emplace_unique_e49c_Lambda_1078 { this_: this },
            __tree_3152___emplace_unique_e49c_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn __emplace_unique_900a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_2ecd {
        __try_key_extraction_string_Lambda_f264(
            __tree_6f32___emplace_unique_900a_Lambda_1078 { this_: this },
            __tree_6f32___emplace_unique_900a_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn __emplace_unique_21c2(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_string_view_ref,
        __args_3: *mut tuple,
    ) -> pair_de78 {
        __try_key_extraction_string_view_6f77(
            __tree_b6eb___emplace_unique_21c2_Lambda_1078 { this_: this },
            __tree_b6eb___emplace_unique_21c2_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn __emplace_unique_64b3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_usize_ref,
        __args_3: *mut tuple,
    ) -> pair_d699 {
        __try_key_extraction_usize_Lambda_742a(
            __tree_c2e5___emplace_unique_64b3_Lambda_1078 { this_: this },
            __tree_c2e5___emplace_unique_64b3_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn __emplace_unique_1627(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_usize_ref_70780,
        __args_3: *mut tuple,
    ) -> pair_c313 {
        __try_key_extraction_usize_Lambda_c1dc(
            __tree_bf3c___emplace_unique_1627_Lambda_1078 { this_: this },
            __tree_bf3c___emplace_unique_1627_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __emplace_unique_string_view_ref(this: *mut Self, __args: *mut string_view) -> pair_44d5 {
        __try_key_extraction_string_Lambda_ed1b(
            __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078 { this_: this },
            __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3152___emplace_unique_e49c_Lambda_1078 {
    pub this_: *mut __tree_3152,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8156___emplace_unique_6ea8_Lambda_1078 {
    pub this_: *mut __tree_8156,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b6eb___emplace_unique_21c2_Lambda_1078 {
    pub this_: *mut __tree_b6eb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_056b___emplace_unique_string_ref_Entry_Lambda_1078 {
    pub this_: *mut __tree_056b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6f32___emplace_unique_900a_Lambda_1078 {
    pub this_: *mut __tree_6f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1078 {
    pub this_: *mut __tree_string_less_allocator_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c2e5___emplace_unique_64b3_Lambda_1078 {
    pub this_: *mut __tree_c2e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bf3c___emplace_unique_1627_Lambda_1078 {
    pub this_: *mut __tree_bf3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1078 {
    pub this_: *mut __tree_cc5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1078 {
    pub this_: *mut __tree_e6ef,
}

impl __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut SelectorRegistry_const_Program_Entry,
    ) -> pair_30e2 {
        let mut parts = __tree_e6ef::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_474f(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_e6ef::__construct_node_string_ref_Entry((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_e6ef::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_fca6(unique_ptr_6a19::get(&raw const h)),
            );
            r = unique_ptr_6a19::release(&raw mut h);
            inserted = true;
        }
        pair_30e2::new_7eaf(__tree_iterator_3fdf::new(r), inserted)
    }
}

impl __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut SelectorRegistry_Generator_Entry,
    ) -> pair_38d9 {
        let mut parts = __tree_cc5a::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_9252(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_cc5a::__construct_node_string_ref_Entry((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_cc5a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8e24(unique_ptr_75e2::get(&raw const h)),
            );
            r = unique_ptr_75e2::release(&raw mut h);
            inserted = true;
        }
        pair_38d9::new_8abb(__tree_iterator_d14f::new(r), inserted)
    }
}

impl __tree_056b___emplace_unique_string_ref_Entry_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut SelectorRegistry_Mutator_Entry,
    ) -> pair_0046 {
        let mut parts = __tree_056b::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_8985(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_056b::__construct_node_string_ref_Entry((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_056b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6b6c(unique_ptr_f24d::get(&raw const h)),
            );
            r = unique_ptr_f24d::release(&raw mut h);
            inserted = true;
        }
        pair_0046::new_d518(__tree_iterator_25f7::new(r), inserted)
    }
}

impl __tree_8156___emplace_unique_6ea8_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_8f3a {
        let mut parts = __tree_8156::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_d463(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_8156::__construct_node_cb9f((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_8156::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_58e9(unique_ptr_67ba::get(&raw const h)),
            );
            r = unique_ptr_67ba::release(&raw mut h);
            inserted = true;
        }
        pair_8f3a::new_a071(__tree_iterator_380e::new(r), inserted)
    }
}

impl __tree_3152___emplace_unique_e49c_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_7c4f5,
        __args2_4: *mut tuple,
    ) -> pair_4f21 {
        let mut parts = __tree_3152::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_fde3(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_3152::__construct_node_0afa((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_3152::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_484e(unique_ptr_473f::__Cr_get_const_d74e0(&raw const h)),
            );
            r = unique_ptr_473f::__Cr_release_325f3(&raw mut h);
            inserted = true;
        }
        pair_4f21::new_b0c9(__tree_iterator_98de::__Cr_new___tree_node_7f6d_ptr_1cb3a(r), inserted)
    }
}

impl __tree_6f32___emplace_unique_900a_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_2ecd {
        let mut parts = __tree_6f32::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_4dd7(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_6f32::__construct_node_a9ac((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_6f32::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_dfcc(unique_ptr_c19f::get(&raw const h)),
            );
            r = unique_ptr_c19f::release(&raw mut h);
            inserted = true;
        }
        pair_2ecd::new_ee74(__tree_iterator_60b0::new(r), inserted)
    }
}

impl __tree_b6eb___emplace_unique_21c2_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string_view,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_string_view_ref,
        __args2_4: *mut tuple,
    ) -> pair_de78 {
        let mut parts = __tree_b6eb::__find_equal_string_view((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_ac2b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b6eb::__construct_node_8527((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b6eb::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_1bd5(unique_ptr_4fde::get(&raw const h)),
            );
            r = unique_ptr_4fde::release(&raw mut h);
            inserted = true;
        }
        pair_de78::new_84ea(__tree_iterator_a6a2::new(r), inserted)
    }
}

impl __tree_c2e5___emplace_unique_64b3_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_usize_ref,
        __args2_4: *mut tuple,
    ) -> pair_d699 {
        let mut parts = __tree_c2e5::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_ed39(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_c2e5::__construct_node_465e((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_c2e5::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_68f7(unique_ptr_b877::get(&raw const h)),
            );
            r = unique_ptr_b877::release(&raw mut h);
            inserted = true;
        }
        pair_d699::new_4ac7(__tree_iterator_7a8e::new(r), inserted)
    }
}

impl __tree_bf3c___emplace_unique_1627_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_usize_ref_70780,
        __args2_4: *mut tuple,
    ) -> pair_c313 {
        let mut parts = __tree_bf3c::__find_equal_usize((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_fa24(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_bf3c::__construct_node_70e5((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_bf3c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4166(unique_ptr_a730::get(&raw const h)),
            );
            r = unique_ptr_a730::release(&raw mut h);
            inserted = true;
        }
        pair_c313::new_0021(__tree_iterator_a2c5::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3152___emplace_unique_e49c_Lambda_1090 {
    pub this_: *mut __tree_3152,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8156___emplace_unique_6ea8_Lambda_1090 {
    pub this_: *mut __tree_8156,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b6eb___emplace_unique_21c2_Lambda_1090 {
    pub this_: *mut __tree_b6eb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_056b___emplace_unique_string_ref_Entry_Lambda_1090 {
    pub this_: *mut __tree_056b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6f32___emplace_unique_900a_Lambda_1090 {
    pub this_: *mut __tree_6f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090 {
    pub this_: *mut __tree_string_less_allocator_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c2e5___emplace_unique_64b3_Lambda_1090 {
    pub this_: *mut __tree_c2e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bf3c___emplace_unique_1627_Lambda_1090 {
    pub this_: *mut __tree_bf3c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_cc5a___emplace_unique_string_ref_Entry_Lambda_1090 {
    pub this_: *mut __tree_cc5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e6ef___emplace_unique_string_ref_Entry_Lambda_1090 {
    pub this_: *mut __tree_e6ef,
}

impl __tree_string_less_allocator_string___emplace_unique_string_view_ref_Lambda_1090 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args2: *mut string_view) -> pair_44d5 {
        let mut h = __tree_string_less_allocator_string::__construct_node_string_view_ref((*this).this_, __args2);
        let ___h = rt::guard(&raw mut h);
        let mut parts = __tree_string_less_allocator_string::__find_equal_string(
            (*this).this_,
            __tree_node_string_void_ptr::__Cr___get_value_b1d25(unique_ptr_23fa::op_arrow(&raw const h)),
        );
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3ff5(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            __tree_string_less_allocator_string::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6ef7(unique_ptr_23fa::__Cr_get_const_675af(&raw const h)),
            );
            r = unique_ptr_23fa::__Cr_release_21530(&raw mut h);
            inserted = true;
        }
        pair_44d5::new_f5fa(__tree_iterator_string_d3f1::__Cr_new___tree_node_string_void_ptr_ptr_ef7f4(r), inserted)
    }
}

impl __tree_u32_less_u32_allocator_u32 {
    #[inline]
    pub unsafe fn __insert_range_unique_bb9b(
        this: *mut Self,
        mut __first: __wrap_iter_u32_ptr,
        __last: __wrap_iter_u32_ptr,
    ) {
        if op_eq___wrap_iter_u32_ptr_ref(__first, __last) {
            return;
        }
        if Self::__root(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left_,
                __static_fancy_pointer_cast_908c(unique_ptr_7285::release(
                    &mut rt::scoped(Self::__Cr___construct_node_u32_ref_u32_ref_2042_46519(this, __first.op_deref())).0,
                )),
            );
            __wrap_iter_u32_ptr::op_inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast_c94d(__tree_max___tree_node_base_void_ptr_ptr(
            __static_fancy_pointer_cast_908c(Self::__root(this)),
        ));
        while !op_eq___wrap_iter_u32_ptr_ref(__first, __last) {
            __try_key_extraction_u32_Lambda_Lambda_u32_ref(
                __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202 {
                    this_: this,
                    __max_node: &raw mut max_node,
                },
                __first.op_deref(),
            );
            __wrap_iter_u32_ptr::op_inc(&raw mut __first);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186 {
    pub this_: *mut __tree_u32_less_u32_allocator_u32,
    pub __max_node: *mut *mut __tree_node_u32_void_ptr,
}

impl __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1186 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const u32, __val: *mut u32) {
        if (*__tree_u32_less_u32_allocator_u32::value_comp((*this).this_))
            .call(*__tree_node_u32_void_ptr::__get_value(*(*this).__max_node), *__key)
        {
            let mut nd = __tree_u32_less_u32_allocator_u32::__Cr___construct_node_u32_ref_u32_ref_2042_46519(
                (*this).this_,
                __val,
            );
            let ___nd = rt::guard(&raw mut nd);
            __tree_u32_less_u32_allocator_u32::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast_519b(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right_,
                __static_fancy_pointer_cast_908c(unique_ptr_7285::get(&raw const nd)),
            );
            *(*this).__max_node = unique_ptr_7285::release(&raw mut nd);
        } else {
            let mut parts = __tree_u32_less_u32_allocator_u32::__find_equal_u32((*this).this_, __key);
            let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
            let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
            if (*child).is_null() {
                let mut nd_2 = __tree_u32_less_u32_allocator_u32::__Cr___construct_node_u32_ref_u32_ref_2042_46519(
                    (*this).this_,
                    __val,
                );
                let ___nd_2 = rt::guard(&raw mut nd_2);
                __tree_u32_less_u32_allocator_u32::__insert_node_at(
                    (*this).this_,
                    *parent,
                    child,
                    __static_fancy_pointer_cast_908c(unique_ptr_7285::release(&raw mut nd_2)),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_u32_less_u32_allocator_u32___insert_range_unique_bb9b_Lambda_1202 {
    pub this_: *mut __tree_u32_less_u32_allocator_u32,
    pub __max_node: *mut *mut __tree_node_u32_void_ptr,
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_60b0 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_60b0::new(__static_fancy_pointer_cast_4dd7(*match_))
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn find_string_view(this: *mut Self, __key: *const string_view) -> __tree_iterator_a6a2 {
        let mut parts = Self::__find_equal_string_view(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_a6a2::new(__static_fancy_pointer_cast_ac2b(*match_))
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_string_d3f1 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_string_d3f1::__Cr_new___tree_node_string_void_ptr_ptr_ef7f4(__static_fancy_pointer_cast_3ff5(
            *match_,
        ))
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_f121 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_f121::new(__static_fancy_pointer_cast_474f(*match_))
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_0ef5 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_0ef5::new(__static_fancy_pointer_cast_9252(*match_))
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_6f40 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_6f40::new(__static_fancy_pointer_cast_8985(*match_))
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn find_string_view(this: *const Self, __key: *const string_view) -> __tree_const_iterator_4a92 {
        let mut parts = Self::__find_equal_string_view_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_4a92::__Cr_new___tree_node_7f6d_ptr_aa7e6(__static_fancy_pointer_cast_fde3(*match_))
    }
}

impl __tree_e6ef {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_cc5a {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_056b {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __find_equal_string_view_const(this: *const Self, __v: *const string_view) -> pair_552f {
        Self::__find_equal_string_view(this as *mut Self, __v)
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__Cr___find_equal_string_string_ref_1944_2dc97(this as *mut Self, __v)
    }
}

impl __tree_8156 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_baff) {
        __tree_8156___tree_deleter::call(&mut __tree_8156___tree_deleter::new(this as *mut allocator_2146), __nd);
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_7f6d) {
        __tree_3152___tree_deleter::call(&mut __tree_3152___tree_deleter::new(this as *mut allocator_3c13), __nd);
    }
}

impl __tree_6f32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_2050) {
        __tree_6f32___tree_deleter::call(&mut __tree_6f32___tree_deleter::new(this as *mut allocator_e372), __nd);
    }
}

impl __tree_b6eb {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_f73e) {
        __tree_b6eb___tree_deleter::call(&mut __tree_b6eb___tree_deleter::new(this as *mut allocator_ae49), __nd);
    }
}

impl __tree_c2e5 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_87f1) {
        __tree_c2e5___tree_deleter::call(&mut __tree_c2e5___tree_deleter::new(this as *mut allocator_07da), __nd);
    }
}

impl __tree_bf3c {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_2f8d) {
        __tree_bf3c___tree_deleter::call(&mut __tree_bf3c___tree_deleter::new(this as *mut allocator_66a9), __nd);
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_string_void_ptr) {
        __tree_string_less_allocator_string___tree_deleter::call(
            &mut __tree_string_less_allocator_string___tree_deleter::new(
                this as *mut allocator___tree_node_string_void_ptr,
            ),
            __nd,
        );
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }
}

impl __tree_3152 {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

impl __tree_string_less_allocator_string {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8156___tree_deleter {
    pub __alloc_: *mut allocator_2146,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3152___tree_deleter {
    pub __alloc_: *mut allocator_3c13,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6f32___tree_deleter {
    pub __alloc_: *mut allocator_e372,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b6eb___tree_deleter {
    pub __alloc_: *mut allocator_ae49,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_c2e5___tree_deleter {
    pub __alloc_: *mut allocator_07da,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bf3c___tree_deleter {
    pub __alloc_: *mut allocator_66a9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_string_less_allocator_string___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_string_void_ptr,
}

impl __tree_8156___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_2146) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_3152___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_3c13) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_6f32___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_e372) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_b6eb___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ae49) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_c2e5___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_07da) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_bf3c___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_66a9) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_string_less_allocator_string___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_string_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_8156___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_baff) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_d463((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_df7d::destroy_695d(*(*this).__alloc_, __tree_node_baff::__get_value(__ptr));
        allocator_traits_df7d::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_d463(right));
    }
}

impl __tree_3152___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_7f6d) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_fde3((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_eb5f::__Cr_destroy_pair_const_string_string_0_allocator_3c13_ref_pair_const_string_string_ptr_b64ad(*(*this).__alloc_, __tree_node_7f6d::__Cr___get_value_2260e(__ptr));
        allocator_traits_eb5f::__Cr_deallocate_allocator_3c13_ref___tree_node_7f6d_ptr_usize_d6118(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::call(this, __static_fancy_pointer_cast_fde3(right));
    }
}

impl __tree_6f32___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_2050) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_4dd7((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_20be::destroy_pair_const_string_vector_Hit_0(
            *(*this).__alloc_,
            __tree_node_2050::__get_value(__ptr),
        );
        allocator_traits_20be::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_4dd7(right));
    }
}

impl __tree_b6eb___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_f73e) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_ac2b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_f528::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_ac2b(right));
    }
}

impl __tree_c2e5___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_87f1) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_ed39((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_6ed0::destroy_pair_const_usize_SignatureInfo_0(
            *(*this).__alloc_,
            __tree_node_87f1::__get_value(__ptr),
        );
        allocator_traits_6ed0::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_ed39(right));
    }
}

impl __tree_bf3c___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_2f8d) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_fa24((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_6708::destroy_pair_const_usize_vector_usize_0(
            *(*this).__alloc_,
            __tree_node_2f8d::__get_value(__ptr),
        );
        allocator_traits_6708::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_fa24(right));
    }
}

impl __tree_string_less_allocator_string___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_string_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3ff5((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_5304::__Cr_destroy_string_0_allocator___tree_node_string_void_ptr_ref_strin_c7aba(
            *(*this).__alloc_,
            __tree_node_string_void_ptr::__Cr___get_value_b1d25(__ptr),
        );
        allocator_traits_5304::__Cr_deallocate_allocator___tree_node_string_void_ptr_ref___tre_068bd(
            (*this).__alloc_,
            __ptr,
            1,
        );
        Self::call(this, __static_fancy_pointer_cast_3ff5(right));
    }
}

impl __tree_3152 {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_fde3((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_string_d2b3::op_assign(
            this as *mut __map_value_compare_string_d2b3,
            *(__t as *mut __map_value_compare_string_d2b3),
        );
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_string_less_allocator_string {
    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_3ff5((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = __static_fancy_pointer_cast_c4f8(Self::__end_node(this));
            (*__t).__begin_node_ = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
            (*__t).__size_ = 0;
        }
    }
}

impl __tree_e6ef {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_fdaf(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_e9bd::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_e9bd::call(&raw const comp, __v, __tree_node_3dba::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8965(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_474f((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8965(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_474f((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_8965(nd), node_ptr);
            }
        }
    }
}

impl __tree_cc5a {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_a7bb(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_38a0::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_38a0::call(&raw const comp, __v, __tree_node_a8e6::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_94b0(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_9252((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_94b0(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_9252((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_94b0(nd), node_ptr);
            }
        }
    }
}

impl __tree_056b {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_08dd(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_a0d3::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_a0d3::call(&raw const comp, __v, __tree_node_39d4::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8db5(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_8985((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8db5(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_8985((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_8db5(nd), node_ptr);
            }
        }
    }
}

impl __tree_8156 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_3afe(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_29f2::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_29f2::call(&raw const comp, __v, __tree_node_baff::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5b9a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_d463((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_5b9a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_d463((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_5b9a(nd), node_ptr);
            }
        }
    }
}

impl __tree_3152 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut __map_value_compare_string_d2b3 = __as_transparent_string_fee6(Self::value_comp(this));
        let comp =
            __lazy_synth_three_way_comparator_91ce::__Cr_new___map_value_compare_string_d2b3_ref_0b8fa(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_91ce::__Cr_call_string_ref_pair_const_string_string_ref_const_6bfaf(
                    &raw const comp,
                    __v,
                    __tree_node_7f6d::__Cr___get_value_2260e(nd),
                );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3c9d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_fde3((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3c9d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_fde3((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_3c9d(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_string_view(this: *mut Self, __v: *const string_view) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut __map_value_compare_string_d2b3 = __as_transparent_string_fee6(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_597a::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_597a::call(
                &raw const comp,
                *__v,
                __tree_node_7f6d::__Cr___get_value_2260e(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3c9d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_fde3((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3c9d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_fde3((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_3c9d(nd), node_ptr);
            }
        }
    }
}

impl __tree_6f32 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_1365(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_8996::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_8996::call(&raw const comp, __v, __tree_node_2050::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_92c5(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_4dd7((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_92c5(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_4dd7((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_92c5(nd), node_ptr);
            }
        }
    }
}

impl __tree_b6eb {
    pub unsafe fn __find_equal_string_view(this: *mut Self, __v: *const string_view) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_view_f84d(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_3d94::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_3d94::call(&raw const comp, *__v, __tree_node_f73e::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_74b6(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_ac2b((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_74b6(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_ac2b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_74b6(nd), node_ptr);
            }
        }
    }
}

impl __tree_c2e5 {
    pub unsafe fn __find_equal_usize(this: *mut Self, __v: *const usize) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_usize_da84(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_0148::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_0148::call(&raw const comp, *__v, __tree_node_87f1::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d677(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_ed39((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d677(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_ed39((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_d677(nd), node_ptr);
            }
        }
    }
}

impl __tree_bf3c {
    pub unsafe fn __find_equal_usize(this: *mut Self, __v: *const usize) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_usize_6959(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_4590::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_4590::call(&raw const comp, *__v, __tree_node_2f8d::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_91cb(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_fa24((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_91cb(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_fa24((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_91cb(nd), node_ptr);
            }
        }
    }
}

impl __tree_string_less_allocator_string {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut less = __as_transparent_string_less_0(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(*transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
                __v,
                __tree_node_string_void_ptr::__Cr___get_value_b1d25(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7c49(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_3ff5((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7c49(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_3ff5((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_7c49(nd), node_ptr);
            }
        }
    }
}

impl __tree_e6ef {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_cc5a {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_056b {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_8156 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_3152 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_6f32 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_b6eb {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_c2e5 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_bf3c {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_string_less_allocator_string {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_e6ef {
    pub unsafe fn __construct_node_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_const_Program_Entry,
    ) -> unique_ptr_6a19 {
        let na: *mut allocator_4725 = Self::__node_alloc(this);
        let mut h = unique_ptr_6a19::new_dac9(
            allocator_traits_e724::allocate(na, 1),
            __tree_node_destructor_2710::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_92eb(unique_ptr_6a19::op_deref_0530(&raw const h), *na, __args, __args_2);
        (*unique_ptr_6a19::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_cc5a {
    pub unsafe fn __construct_node_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_Generator_Entry,
    ) -> unique_ptr_75e2 {
        let na: *mut allocator_6a3b = Self::__node_alloc(this);
        let mut h = unique_ptr_75e2::new_e755(
            allocator_traits_d823::allocate(na, 1),
            __tree_node_destructor_c2d7::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_7555(unique_ptr_75e2::op_deref_3139(&raw const h), *na, __args, __args_2);
        (*unique_ptr_75e2::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_056b {
    pub unsafe fn __construct_node_string_ref_Entry(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut SelectorRegistry_Mutator_Entry,
    ) -> unique_ptr_f24d {
        let na: *mut allocator_2a65 = Self::__node_alloc(this);
        let mut h = unique_ptr_f24d::new_c89e(
            allocator_traits_6a76::allocate(na, 1),
            __tree_node_destructor_50ad::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c921(unique_ptr_f24d::op_deref_465b(&raw const h), *na, __args, __args_2);
        (*unique_ptr_f24d::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_8156 {
    pub unsafe fn __construct_node_cb9f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_67ba {
        let na: *mut allocator_2146 = Self::__node_alloc(this);
        let mut h = unique_ptr_67ba::new_261a(
            allocator_traits_df7d::allocate(na, 1),
            __tree_node_destructor_9eae::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_3f03(unique_ptr_67ba::op_deref_d857(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_67ba::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_3152 {
    pub unsafe fn __construct_node_0afa(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_7c4f5,
        __args_3: *mut tuple,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__node_alloc(this);
        let mut h = unique_ptr_473f::new_880e(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_6660d(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_3f0c7(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_7c7e(unique_ptr_473f::op_deref_6b04(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_473f::__Cr_get_deleter_d7ba9(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_6f32 {
    pub unsafe fn __construct_node_a9ac(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_c19f {
        let na: *mut allocator_e372 = Self::__node_alloc(this);
        let mut h = unique_ptr_c19f::new_285a(
            allocator_traits_20be::allocate(na, 1),
            __tree_node_destructor_1962::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ede0(unique_ptr_c19f::op_deref_15ee(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_c19f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_b6eb {
    pub unsafe fn __construct_node_8527(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_string_view_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_4fde {
        let na: *mut allocator_ae49 = Self::__node_alloc(this);
        let mut h = unique_ptr_4fde::new_2e6f(
            allocator_traits_f528::allocate(na, 1),
            __tree_node_destructor_60b2::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_6b37(unique_ptr_4fde::op_deref_03a4(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_4fde::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_c2e5 {
    pub unsafe fn __construct_node_465e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_usize_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_b877 {
        let na: *mut allocator_07da = Self::__node_alloc(this);
        let mut h = unique_ptr_b877::new_6d2b(
            allocator_traits_6ed0::allocate(na, 1),
            __tree_node_destructor_d0ff::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_32ea(unique_ptr_b877::op_deref_bc90(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_b877::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_bf3c {
    pub unsafe fn __construct_node_70e5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_usize_ref_70780,
        __args_3: *mut tuple,
    ) -> unique_ptr_a730 {
        let na: *mut allocator_66a9 = Self::__node_alloc(this);
        let mut h = unique_ptr_a730::new_b41a(
            allocator_traits_6708::allocate(na, 1),
            __tree_node_destructor_aefc::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2c8e(unique_ptr_a730::op_deref_309b(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_a730::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_string_less_allocator_string {
    pub unsafe fn __construct_node_string_view_ref(this: *mut Self, __args: *mut string_view) -> unique_ptr_23fa {
        let na: *mut allocator___tree_node_string_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_23fa::new_6912(
            allocator_traits_5304::__Cr_allocate_allocator___tree_node_string_void_ptr_ref_usize_b81eb(na, 1),
            __tree_node_destructor_ed72::__Cr_new_allocator___tree_node_string_void_ptr_ref_bool_9c65c(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ae4a(unique_ptr_23fa::op_deref_56e7(&raw const h), *na, *__args);
        (*unique_ptr_23fa::__Cr_get_deleter_4f946(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_u32_less_u32_allocator_u32 {
    pub unsafe fn __Cr___construct_node_u32_ref_u32_ref_2042_46519(
        this: *mut Self,
        __args: *mut u32,
    ) -> unique_ptr_7285 {
        let na: *mut allocator___tree_node_u32_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_7285::new_1bae(
            allocator_traits_f64e::allocate(na, 1),
            __tree_node_destructor_7eb3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_df3a(unique_ptr_7285::op_deref___tree_node_u32_void_ptr_ptr_0(&raw const h), *na, *__args);
        (*unique_ptr_7285::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}
