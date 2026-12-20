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

use crate::include::v8_isolate::Isolate;
use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_b863, __static_fancy_pointer_cast_c4f8,
    pointer_traits_ee1e,
};
use crate::lib::__tree::{
    __tree_balance_after_insert___tree_node_base_void_ptr_ptr, __tree_end_node___tree_node_base_void_ptr_ptr,
    __tree_next_iter_70f5, __tree_node_base_void_ptr, __tree_prev_iter_dacf,
    __tree_remove___tree_node_base_void_ptr_ptr,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_552f};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::__memory::allocator::allocator_cae8;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_6868;
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_58f7, __static_fancy_pointer_cast_c002,
};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_8323_18323;
use crate::src::copies::lib::__tree::{
    __tree_32b9, __tree_iterator_ce59, __tree_node___value_type_u32_u32_void_ptr, __tree_node_destructor_2c43,
};
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::__Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243;
use crate::src::copies::lib::__utility::pair::pair_8699;
use crate::src::copies::lib::tuple::{__Cr_tuple_Isolate_ptr_ref_5cd55, __Cr_tuple_u32_ref_e6c8d};
use crate::src::d8::copies::lib::__functional::operations::less_shared_ptr_Worker;
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_0548, allocator_1706, allocator_6ad8, allocator_ba54, allocator_c3ac, allocator_d320, allocator_ebb0,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_50ee, allocator_traits_60ff, allocator_traits_8a0a, allocator_traits_8f86, allocator_traits_9e19,
    allocator_traits_b3f0, allocator_traits_c483,
};
use crate::src::d8::copies::lib::__memory::construct_at::{
    __construct_at_2f60, __construct_at_57d1, __construct_at_68eb, __construct_at_9884, __construct_at_ae3e,
    __construct_at_efab, __construct_at_fc2c, __construct_at_fc9c,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_006d, __static_fancy_pointer_cast_1f0b, __static_fancy_pointer_cast_3a75,
    __static_fancy_pointer_cast_4595, __static_fancy_pointer_cast_461b, __static_fancy_pointer_cast_4f7a,
    __static_fancy_pointer_cast_6400, __static_fancy_pointer_cast_6e9c, __static_fancy_pointer_cast_77fc,
    __static_fancy_pointer_cast_8012, __static_fancy_pointer_cast_8060, __static_fancy_pointer_cast_862f,
    __static_fancy_pointer_cast_869b, __static_fancy_pointer_cast_9341, __static_fancy_pointer_cast_982e,
    __static_fancy_pointer_cast_9f1f, __static_fancy_pointer_cast_a081, __static_fancy_pointer_cast_a1e2,
    __static_fancy_pointer_cast_a429, __static_fancy_pointer_cast_aa77, __static_fancy_pointer_cast_d7da,
    __static_fancy_pointer_cast_e236, __static_fancy_pointer_cast_e4a6, __static_fancy_pointer_cast_e68b,
    __static_fancy_pointer_cast_f328, __static_fancy_pointer_cast_f4b4, __static_fancy_pointer_cast_f5d1,
    __static_fancy_pointer_cast_fa6b, pointer_traits_7e71, pointer_traits_ef25,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_Worker;
use crate::src::d8::copies::lib::__memory::unique_ptr::{
    unique_ptr_1a9f, unique_ptr_24fd, unique_ptr_4622, unique_ptr_474e, unique_ptr_4c1c, unique_ptr_60e4,
    unique_ptr_996c,
};
use crate::src::d8::copies::lib::__type_traits::make_transparent::{
    __as_transparent_0eea, __as_transparent_3b35, __as_transparent_Isolate_ptr_1e2b, __as_transparent_c9a9,
    __as_transparent_e7a2, __as_transparent_f7df, __as_transparent_string_4f56,
};
use crate::src::d8::copies::lib::__utility::lazy_synth_three_way_comparator::__lazy_synth_three_way_comparator_less_9a70;
use crate::src::d8::copies::lib::__utility::pair::{
    pair_1e21, pair_3d0d, pair_4c43, pair_4d86, pair_54d3, pair_84e5, pair_9589, pair_Global_Context_Global_Function,
    pair_a57d, pair_b632, pair_c3ae, pair_cfc1, pair_const_string_TimeTicks, pair_ef31, pair_f574, pair_f6dd,
    pair_string_ModuleType, pair_string_ScriptType,
};
use crate::src::d8::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_0c9b, __try_key_extraction_1643, __try_key_extraction_29cb, __try_key_extraction_8c76,
    __try_key_extraction_Isolate_ptr_dea1, __try_key_extraction_ae46, __try_key_extraction_string_Lambda_3cbb,
    __try_key_extraction_u32_Lambda_3008,
};
use crate::src::d8::copies::lib::map::{
    __lazy_synth_three_way_comparator_1a85, __lazy_synth_three_way_comparator_2e26,
    __lazy_synth_three_way_comparator_3f1d, __lazy_synth_three_way_comparator_71c2,
    __lazy_synth_three_way_comparator_9534, __lazy_synth_three_way_comparator_a463,
    __lazy_synth_three_way_comparator_ac30, __lazy_synth_three_way_comparator_f2ac, __map_value_compare_9f9d,
    __map_value_compare_Isolate_ptr_55e8, __map_value_compare_b414, __map_value_compare_dab2, __map_value_compare_f7b6,
    __map_value_compare_string_b7af,
};
use crate::src::d8::copies::lib::tuple::{tuple_TimeTicks_ref, tuple_pair_string_ScriptType_ref};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_be16 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_9589,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_87d6 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_4c43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_6a53 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_f574,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_d746 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_ef31,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_60e9 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_c5ae {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_54d3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_shared_ptr_Worker_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: shared_ptr_Worker,
}

impl __tree_node_be16 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_9589 { &raw mut (*this).__value_ }
}

impl __tree_node_87d6 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_4c43 { &raw mut (*this).__value_ }
}

impl __tree_node_6a53 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_f574 { &raw mut (*this).__value_ }
}

impl __tree_node_d746 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_ef31 { &raw mut (*this).__value_ }
}

impl __tree_node_60e9 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_TimeTicks { &raw mut (*this).__value_ }
}

impl __tree_node_c5ae {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_54d3 { &raw mut (*this).__value_ }
}

impl __tree_node_shared_ptr_Worker_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut shared_ptr_Worker { &raw mut (*this).__value_ }
}

impl __tree_node_be16 {
    #[inline]
    pub unsafe fn ctor_f541(this: *mut Self, __na: allocator_ebb0, __args: *mut pair_cfc1) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_b3f0::construct_e395(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_87d6 {
    #[inline]
    pub unsafe fn ctor_4ea2(this: *mut Self, __na: allocator_d320, __args: *mut pair_b632) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_60ff::construct_cf77(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_6a53 {
    #[inline]
    pub unsafe fn ctor_9228(
        this: *mut Self,
        __na: allocator_6ad8,
        __args: piecewise_construct_t,
        __args_3: tuple_pair_string_ScriptType_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_8f86::construct_27e4(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_d746 {
    #[inline]
    pub unsafe fn ctor_25e2(
        this: *mut Self,
        __na: allocator_1706,
        __args: shared_ptr_Worker,
        __args_3: *mut pair_Global_Context_Global_Function,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_9e19::construct_2303(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_60e9 {
    #[inline]
    pub unsafe fn ctor_0a12(
        this: *mut Self,
        __na: allocator_0548,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple_TimeTicks_ref,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_50ee::construct_52ee(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_u32_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_8aa0(
        this: *mut Self,
        __na: allocator_cae8,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_u32_ref_e6c8d,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_6868::construct_e73c(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_c5ae {
    #[inline]
    pub unsafe fn ctor_142b(
        this: *mut Self,
        __na: allocator_ba54,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_Isolate_ptr_ref_5cd55,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_8a0a::construct_fc7d(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_shared_ptr_Worker_void_ptr {
    #[inline]
    pub unsafe fn ctor_eee6(this: *mut Self, __na: allocator_c3ac, __args: *mut shared_ptr_Worker) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_c483::construct_3df4(__na, Self::__get_value(this), __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_ca1a {
    pub __na_: *mut allocator_ebb0,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_1998 {
    pub __na_: *mut allocator_d320,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_192d {
    pub __na_: *mut allocator_6ad8,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_dbac {
    pub __na_: *mut allocator_1706,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_87ef {
    pub __na_: *mut allocator_0548,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_a254 {
    pub __na_: *mut allocator_ba54,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_b233 {
    pub __na_: *mut allocator_c3ac,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_ca1a {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ebb0, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_1998 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_d320, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_192d {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_6ad8, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_dbac {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_1706, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_87ef {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_0548, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_a254 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ba54, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_b233 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_c3ac, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_ca1a {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_be16) {
        if (*this).__value_constructed {
            allocator_traits_b3f0::destroy_3dc6(*(*this).__na_, __tree_node_be16::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_b3f0::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_1998 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_87d6) {
        if (*this).__value_constructed {
            allocator_traits_60ff::destroy_f2ce(*(*this).__na_, __tree_node_87d6::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_60ff::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_192d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_6a53) {
        if (*this).__value_constructed {
            allocator_traits_8f86::destroy_7b94(*(*this).__na_, __tree_node_6a53::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_8f86::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_dbac {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_d746) {
        if (*this).__value_constructed {
            allocator_traits_9e19::destroy_11eb(*(*this).__na_, __tree_node_d746::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_9e19::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_87ef {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_60e9) {
        if (*this).__value_constructed {
            allocator_traits_50ee::destroy_pair_const_string_TimeTicks_0(
                *(*this).__na_,
                __tree_node_60e9::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_50ee::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_a254 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_c5ae) {
        if (*this).__value_constructed {
            allocator_traits_8a0a::destroy_0883(*(*this).__na_, __tree_node_c5ae::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_8a0a::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_b233 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_shared_ptr_Worker_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_c483::destroy_shared_ptr_Worker_0(
                *(*this).__na_,
                __tree_node_shared_ptr_Worker_void_ptr::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_c483::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_c53f {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_3784 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_9024 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a665 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a414 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_538c {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_8861 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_c53f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_9589 { __tree_node_be16::__get_value(Self::__get_np(this)) }
}

impl __tree_iterator_3784 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_4c43 { __tree_node_87d6::__get_value(Self::__get_np(this)) }
}

impl __tree_iterator_9024 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_f574 { __tree_node_6a53::__get_value(Self::__get_np(this)) }
}

impl __tree_iterator_a414 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_TimeTicks {
        __tree_node_60e9::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_9024 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_f574 {
        pointer_traits_ef25::pointer_to(__tree_node_6a53::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_538c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_54d3 {
        pointer_traits_7e71::pointer_to(__tree_node_c5ae::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_c53f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_a665 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_a414 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_538c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_8861 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_ce59 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b863(__tree_prev_iter_dacf((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_iterator_c53f_ref(__x: __tree_iterator_c53f, __y: __tree_iterator_c53f) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_8861_ref(__x: __tree_iterator_8861, __y: __tree_iterator_8861) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_538c_ref(__x: __tree_iterator_538c, __y: __tree_iterator_538c) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_9024_ref(__x: __tree_iterator_9024, __y: __tree_iterator_9024) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_3784, __y: __tree_iterator_3784) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_eq___tree_iterator_a414_ref(__x: __tree_iterator_a414, __y: __tree_iterator_a414) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_a665_ref(__x: __tree_iterator_a665, __y: __tree_iterator_a665) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_iterator_c53f_ref(__x: __tree_iterator_c53f, __y: __tree_iterator_c53f) -> bool {
    !op_eq___tree_iterator_c53f_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_538c_ref(__x: __tree_iterator_538c, __y: __tree_iterator_538c) -> bool {
    !op_eq___tree_iterator_538c_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_9024_ref(__x: __tree_iterator_9024, __y: __tree_iterator_9024) -> bool {
    !op_eq___tree_iterator_9024_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_3784, __y: __tree_iterator_3784) -> bool { !op_eq(__x, __y) }

impl __tree_iterator_c53f {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_be16) -> Self { Self { __ptr_: __static_fancy_pointer_cast_6e9c(__p) } }
}

impl __tree_iterator_3784 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_87d6) -> Self { Self { __ptr_: __static_fancy_pointer_cast_f328(__p) } }
}

impl __tree_iterator_9024 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_6a53) -> Self { Self { __ptr_: __static_fancy_pointer_cast_006d(__p) } }
}

impl __tree_iterator_a665 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_d746) -> Self { Self { __ptr_: __static_fancy_pointer_cast_1f0b(__p) } }
}

impl __tree_iterator_a414 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_60e9) -> Self { Self { __ptr_: __static_fancy_pointer_cast_8060(__p) } }
}

impl __tree_iterator_538c {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_c5ae) -> Self { Self { __ptr_: __static_fancy_pointer_cast_e236(__p) } }
}

impl __tree_iterator_8861 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_shared_ptr_Worker_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_982e(__p) }
    }
}

impl __tree_iterator_c53f {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_3784 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_9024 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a665 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a414 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_538c {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_8861 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_c53f {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_be16 {
        __static_fancy_pointer_cast_aa77((*this).__ptr_)
    }
}

impl __tree_iterator_3784 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_87d6 {
        __static_fancy_pointer_cast_3a75((*this).__ptr_)
    }
}

impl __tree_iterator_9024 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_6a53 {
        __static_fancy_pointer_cast_f5d1((*this).__ptr_)
    }
}

impl __tree_iterator_a414 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_60e9 {
        __static_fancy_pointer_cast_869b((*this).__ptr_)
    }
}

impl __tree_iterator_538c {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_c5ae {
        __static_fancy_pointer_cast_a1e2((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_2ee8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_05fa {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_a0aa {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_094e {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_33fb {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_2ee8 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_c53f) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_05fa {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_a665) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_a0aa {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_a414) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_094e {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_538c) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_33fb {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_8861) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_2ee8 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_9589 {
        __tree_node_be16::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_05fa {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_ef31 {
        __tree_node_d746::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_a0aa {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_TimeTicks {
        __tree_node_60e9::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_094e {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_54d3 {
        __tree_node_c5ae::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_33fb {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const shared_ptr_Worker {
        __tree_node_shared_ptr_Worker_void_ptr::__get_value(Self::__get_np(this))
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_05fa_ref(
    __x: __tree_const_iterator_05fa,
    __y: __tree_const_iterator_05fa,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_33fb_ref(
    __x: __tree_const_iterator_33fb,
    __y: __tree_const_iterator_33fb,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_33fb_ref(
    __x: __tree_const_iterator_33fb,
    __y: __tree_const_iterator_33fb,
) -> bool {
    !op_eq___tree_const_iterator_33fb_ref(__x, __y)
}

impl __tree_const_iterator_05fa {
    #[inline]
    pub unsafe fn new___tree_node_d746_ptr(__p: *mut __tree_node_d746) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_1f0b(__p) }
    }
}

impl __tree_const_iterator_33fb {
    #[inline]
    pub unsafe fn new___tree_node_shared_ptr_Worker_void_ptr_ptr(
        __p: *mut __tree_node_shared_ptr_Worker_void_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_982e(__p) }
    }
}

impl __tree_const_iterator_05fa {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_33fb {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_2ee8 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_be16 {
        __static_fancy_pointer_cast_aa77((*this).__ptr_)
    }
}

impl __tree_const_iterator_05fa {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_d746 {
        __static_fancy_pointer_cast_e68b((*this).__ptr_)
    }
}

impl __tree_const_iterator_a0aa {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_60e9 {
        __static_fancy_pointer_cast_869b((*this).__ptr_)
    }
}

impl __tree_const_iterator_094e {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_c5ae {
        __static_fancy_pointer_cast_a1e2((*this).__ptr_)
    }
}

impl __tree_const_iterator_33fb {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
        __static_fancy_pointer_cast_9f1f((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d522 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bc3 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2746 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f33f {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bcbe {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_daff {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1433 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ebb0 { this as *mut allocator_ebb0 }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_d320 { this as *mut allocator_d320 }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_6ad8 { this as *mut allocator_6ad8 }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_1706 { this as *mut allocator_1706 }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_0548 { this as *mut allocator_0548 }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ba54 { this as *mut allocator_ba54 }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c3ac { this as *mut allocator_c3ac }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_9f9d { this as *mut __map_value_compare_9f9d }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_b414 { this as *mut __map_value_compare_b414 }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_f7b6 { this as *mut __map_value_compare_f7b6 }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_dab2 { this as *mut __map_value_compare_dab2 }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_b7af {
        this as *mut __map_value_compare_string_b7af
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_Isolate_ptr_55e8 {
        this as *mut __map_value_compare_Isolate_ptr_55e8
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_shared_ptr_Worker { this as *mut less_shared_ptr_Worker }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_9f9d {
        this as *const __map_value_compare_9f9d
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_b414 {
        this as *const __map_value_compare_b414
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_be16 {
        __static_fancy_pointer_cast_f4b4((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_87d6 {
        __static_fancy_pointer_cast_77fc((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_6a53 {
        __static_fancy_pointer_cast_461b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_d746 {
        __static_fancy_pointer_cast_e4a6((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_60e9 {
        __static_fancy_pointer_cast_4f7a((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_c5ae {
        __static_fancy_pointer_cast_a081((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_shared_ptr_Worker_void_ptr {
        __static_fancy_pointer_cast_a429((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_9f9d) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_b414) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_f7b6) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_dab2) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_b7af) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_Isolate_ptr_55e8) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_shared_ptr_Worker) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_c53f {
        __tree_iterator_c53f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_3784 {
        __tree_iterator_3784::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_9024 {
        __tree_iterator_9024::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a665 {
        __tree_iterator_a665::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a414 {
        __tree_iterator_a414::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_538c {
        __tree_iterator_538c::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_8861 {
        __tree_iterator_8861::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_05fa {
        __tree_const_iterator_05fa::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_33fb {
        __tree_const_iterator_33fb::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn __emplace_unique_f770(this: *mut Self, __args: *mut pair_cfc1) -> pair_3d0d {
        __try_key_extraction_8c76(
            __tree_d522___emplace_unique_f770_Lambda_1078 { this_: this },
            __tree_d522___emplace_unique_f770_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn __emplace_unique_489e(this: *mut Self, __args: *mut pair_b632) -> pair_1e21 {
        __try_key_extraction_ae46(
            __tree_4bc3___emplace_unique_489e_Lambda_1078 { this_: this },
            __tree_4bc3___emplace_unique_489e_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn __emplace_unique_3f45(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_string_ScriptType_ref,
        __args_3: *mut tuple,
    ) -> pair_a57d {
        __try_key_extraction_1643(
            __tree_2746___emplace_unique_3f45_Lambda_1078 { this_: this },
            __tree_2746___emplace_unique_3f45_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __emplace_unique_5f97(
        this: *mut Self,
        __args: *const shared_ptr_Worker,
        __args_2: *mut pair_Global_Context_Global_Function,
    ) -> pair_c3ae {
        __try_key_extraction_0c9b(
            __tree_f33f___emplace_unique_5f97_Lambda_1078 { this_: this },
            __tree_f33f___emplace_unique_5f97_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn __emplace_unique_3025(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple_TimeTicks_ref,
    ) -> pair_84e5 {
        __try_key_extraction_string_Lambda_3cbb(
            __tree_bcbe___emplace_unique_3025_Lambda_1078 { this_: this },
            __tree_bcbe___emplace_unique_3025_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_32b9 {
    #[inline]
    pub unsafe fn __emplace_unique_257a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_e6c8d,
        __args_3: *mut tuple,
    ) -> pair_8699 {
        __try_key_extraction_u32_Lambda_3008(
            __tree_32b9___emplace_unique_257a_Lambda_1078 { this_: this },
            __tree_32b9___emplace_unique_257a_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn __emplace_unique_a8d5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_Isolate_ptr_ref_5cd55,
        __args_3: *mut tuple,
    ) -> pair_f6dd {
        __try_key_extraction_Isolate_ptr_dea1(
            __tree_daff___emplace_unique_a8d5_Lambda_1078 { this_: this },
            __tree_daff___emplace_unique_a8d5_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __emplace_unique_shared_ptr_Worker(this: *mut Self, __args: *mut shared_ptr_Worker) -> pair_4d86 {
        __try_key_extraction_29cb(
            __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1078 { this_: this },
            __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1090 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2746___emplace_unique_3f45_Lambda_1078 {
    pub this_: *mut __tree_2746,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bcbe___emplace_unique_3025_Lambda_1078 {
    pub this_: *mut __tree_bcbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d522___emplace_unique_f770_Lambda_1078 {
    pub this_: *mut __tree_d522,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f33f___emplace_unique_5f97_Lambda_1078 {
    pub this_: *mut __tree_f33f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1078 {
    pub this_: *mut __tree_1433,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_32b9___emplace_unique_257a_Lambda_1078 {
    pub this_: *mut __tree_32b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bc3___emplace_unique_489e_Lambda_1078 {
    pub this_: *mut __tree_4bc3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_daff___emplace_unique_a8d5_Lambda_1078 {
    pub this_: *mut __tree_daff,
}

impl __tree_d522___emplace_unique_f770_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const pair_string_ModuleType, __args2: *mut pair_cfc1) -> pair_3d0d {
        let mut parts = __tree_d522::__find_equal_pair_string_ModuleType((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f4b4(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_d522::__construct_node_7c26((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_d522::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_6400(unique_ptr_4622::get(&raw const h)),
            );
            r = unique_ptr_4622::release(&raw mut h);
            inserted = true;
        }
        pair_3d0d::new_78bc(__tree_iterator_c53f::new(r), inserted)
    }
}

impl __tree_4bc3___emplace_unique_489e_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const pair_string_ModuleType, __args2: *mut pair_b632) -> pair_1e21 {
        let mut parts = __tree_4bc3::__find_equal_pair_string_ModuleType((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_77fc(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_4bc3::__construct_node_d10e((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_4bc3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_8012(unique_ptr_474e::get(&raw const h)),
            );
            r = unique_ptr_474e::release(&raw mut h);
            inserted = true;
        }
        pair_1e21::new_4ecf(__tree_iterator_3784::new(r), inserted)
    }
}

impl __tree_2746___emplace_unique_3f45_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const pair_string_ScriptType,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_pair_string_ScriptType_ref,
        __args2_4: *mut tuple,
    ) -> pair_a57d {
        let mut parts = __tree_2746::__find_equal_pair_string_ScriptType((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_461b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2746::__construct_node_1b5c((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_2746::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_d7da(unique_ptr_60e4::get(&raw const h)),
            );
            r = unique_ptr_60e4::release(&raw mut h);
            inserted = true;
        }
        pair_a57d::new_ab00(__tree_iterator_9024::new(r), inserted)
    }
}

impl __tree_f33f___emplace_unique_5f97_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const shared_ptr_Worker,
        __args2: *const shared_ptr_Worker,
        __args2_3: *mut pair_Global_Context_Global_Function,
    ) -> pair_c3ae {
        let mut parts = __tree_f33f::__find_equal_shared_ptr_Worker((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_e4a6(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_f33f::__construct_node_65fe((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_f33f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_9341(unique_ptr_24fd::get(&raw const h)),
            );
            r = unique_ptr_24fd::release(&raw mut h);
            inserted = true;
        }
        pair_c3ae::new_536f(__tree_iterator_a665::new(r), inserted)
    }
}

impl __tree_bcbe___emplace_unique_3025_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple_TimeTicks_ref,
    ) -> pair_84e5 {
        let mut parts = __tree_bcbe::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_4f7a(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_bcbe::__construct_node_56cf((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_bcbe::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_fa6b(unique_ptr_996c::get(&raw const h)),
            );
            r = unique_ptr_996c::release(&raw mut h);
            inserted = true;
        }
        pair_84e5::new_6e4a(__tree_iterator_a414::new(r), inserted)
    }
}

impl __tree_32b9___emplace_unique_257a_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const u32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_u32_ref_e6c8d,
        __args2_4: *mut tuple,
    ) -> pair_8699 {
        let mut parts = __tree_32b9::__find_equal_u32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_c002(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_32b9::__construct_node_2c41((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_32b9::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_58f7(__Cr_unique_ptr_8323_18323::get(&raw const h)),
            );
            r = __Cr_unique_ptr_8323_18323::release(&raw mut h);
            inserted = true;
        }
        pair_8699::new_878c(__tree_iterator_ce59::new(r), inserted)
    }
}

impl __tree_daff___emplace_unique_a8d5_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut Isolate,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_Isolate_ptr_ref_5cd55,
        __args2_4: *mut tuple,
    ) -> pair_f6dd {
        let mut parts = __tree_daff::__find_equal_Isolate_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_a081(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_daff::__construct_node_8d9c((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_daff::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_862f(unique_ptr_1a9f::get(&raw const h)),
            );
            r = unique_ptr_1a9f::release(&raw mut h);
            inserted = true;
        }
        pair_f6dd::new_b1eb(__tree_iterator_538c::new(r), inserted)
    }
}

impl __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const shared_ptr_Worker,
        __args2: *mut shared_ptr_Worker,
    ) -> pair_4d86 {
        let mut parts = __tree_1433::__find_equal_shared_ptr_Worker((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_a429(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_1433::__construct_node_shared_ptr_Worker((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_1433::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_4595(unique_ptr_4c1c::get(&raw const h)),
            );
            r = unique_ptr_4c1c::release(&raw mut h);
            inserted = true;
        }
        pair_4d86::new_b3b0(__tree_iterator_8861::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2746___emplace_unique_3f45_Lambda_1090 {
    pub this_: *mut __tree_2746,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bcbe___emplace_unique_3025_Lambda_1090 {
    pub this_: *mut __tree_bcbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d522___emplace_unique_f770_Lambda_1090 {
    pub this_: *mut __tree_d522,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f33f___emplace_unique_5f97_Lambda_1090 {
    pub this_: *mut __tree_f33f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1433___emplace_unique_shared_ptr_Worker_Lambda_1090 {
    pub this_: *mut __tree_1433,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_32b9___emplace_unique_257a_Lambda_1090 {
    pub this_: *mut __tree_32b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bc3___emplace_unique_489e_Lambda_1090 {
    pub this_: *mut __tree_4bc3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_daff___emplace_unique_a8d5_Lambda_1090 {
    pub this_: *mut __tree_daff,
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn find_pair_string_ModuleType(
        this: *mut Self,
        __key: *const pair_string_ModuleType,
    ) -> __tree_iterator_c53f {
        let mut parts = Self::__find_equal_pair_string_ModuleType(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_c53f::new(__static_fancy_pointer_cast_f4b4(*match_))
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn find_pair_string_ModuleType(
        this: *mut Self,
        __key: *const pair_string_ModuleType,
    ) -> __tree_iterator_3784 {
        let mut parts = Self::__find_equal_pair_string_ModuleType(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_3784::new(__static_fancy_pointer_cast_77fc(*match_))
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn find_pair_string_ScriptType(
        this: *mut Self,
        __key: *const pair_string_ScriptType,
    ) -> __tree_iterator_9024 {
        let mut parts = Self::__find_equal_pair_string_ScriptType(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_9024::new(__static_fancy_pointer_cast_461b(*match_))
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn find_shared_ptr_Worker(this: *mut Self, __key: *const shared_ptr_Worker) -> __tree_iterator_a665 {
        let mut parts = Self::__find_equal_shared_ptr_Worker(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_a665::new(__static_fancy_pointer_cast_e4a6(*match_))
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_a414 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_a414::new(__static_fancy_pointer_cast_4f7a(*match_))
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn find_Isolate_ptr(this: *mut Self, __key: *const *mut Isolate) -> __tree_iterator_538c {
        let mut parts = Self::__find_equal_Isolate_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_538c::new(__static_fancy_pointer_cast_a081(*match_))
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn find_shared_ptr_Worker(this: *mut Self, __key: *const shared_ptr_Worker) -> __tree_iterator_8861 {
        let mut parts = Self::__find_equal_shared_ptr_Worker(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_8861::new(__static_fancy_pointer_cast_a429(*match_))
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn find_shared_ptr_Worker_const(
        this: *const Self,
        __key: *const shared_ptr_Worker,
    ) -> __tree_const_iterator_05fa {
        let mut parts = Self::__find_equal_shared_ptr_Worker_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_05fa::new___tree_node_d746_ptr(__static_fancy_pointer_cast_e4a6(*match_))
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn find_shared_ptr_Worker_const(
        this: *const Self,
        __key: *const shared_ptr_Worker,
    ) -> __tree_const_iterator_33fb {
        let mut parts = Self::__find_equal_shared_ptr_Worker_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_33fb::new___tree_node_shared_ptr_Worker_void_ptr_ptr(__static_fancy_pointer_cast_a429(
            *match_,
        ))
    }
}

impl __tree_32b9 {
    #[inline]
    pub unsafe fn __upper_bound_unique_u32(this: *mut Self, __v: *const u32) -> __tree_iterator_ce59 {
        __tree_iterator_ce59::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_0_u32(this, __v),
        )
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn __find_equal_shared_ptr_Worker_const(this: *const Self, __v: *const shared_ptr_Worker) -> pair_552f {
        Self::__find_equal_shared_ptr_Worker(this as *mut Self, __v)
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn __find_equal_shared_ptr_Worker_const(this: *const Self, __v: *const shared_ptr_Worker) -> pair_552f {
        Self::__find_equal_shared_ptr_Worker(this as *mut Self, __v)
    }
}

impl __tree_d522 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_be16) {
        __tree_d522___tree_deleter::call(&mut __tree_d522___tree_deleter::new(this as *mut allocator_ebb0), __nd);
    }
}

impl __tree_4bc3 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_87d6) {
        __tree_4bc3___tree_deleter::call(&mut __tree_4bc3___tree_deleter::new(this as *mut allocator_d320), __nd);
    }
}

impl __tree_2746 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_6a53) {
        __tree_2746___tree_deleter::call(&mut __tree_2746___tree_deleter::new(this as *mut allocator_6ad8), __nd);
    }
}

impl __tree_f33f {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_d746) {
        __tree_f33f___tree_deleter::call(&mut __tree_f33f___tree_deleter::new(this as *mut allocator_1706), __nd);
    }
}

impl __tree_bcbe {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_60e9) {
        __tree_bcbe___tree_deleter::call(&mut __tree_bcbe___tree_deleter::new(this as *mut allocator_0548), __nd);
    }
}

impl __tree_daff {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_c5ae) {
        __tree_daff___tree_deleter::call(&mut __tree_daff___tree_deleter::new(this as *mut allocator_ba54), __nd);
    }
}

impl __tree_1433 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_shared_ptr_Worker_void_ptr) {
        __tree_1433___tree_deleter::call(&mut __tree_1433___tree_deleter::new(this as *mut allocator_c3ac), __nd);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_d522___tree_deleter {
    pub __alloc_: *mut allocator_ebb0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bc3___tree_deleter {
    pub __alloc_: *mut allocator_d320,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2746___tree_deleter {
    pub __alloc_: *mut allocator_6ad8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_f33f___tree_deleter {
    pub __alloc_: *mut allocator_1706,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_bcbe___tree_deleter {
    pub __alloc_: *mut allocator_0548,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_daff___tree_deleter {
    pub __alloc_: *mut allocator_ba54,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_1433___tree_deleter {
    pub __alloc_: *mut allocator_c3ac,
}

impl __tree_d522___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ebb0) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_4bc3___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_d320) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_2746___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_6ad8) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_f33f___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_1706) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_bcbe___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_0548) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_daff___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ba54) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_1433___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_c3ac) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_d522___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_be16) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_f4b4((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_b3f0::destroy_3dc6(*(*this).__alloc_, __tree_node_be16::__get_value(__ptr));
        allocator_traits_b3f0::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_f4b4(right));
    }
}

impl __tree_4bc3___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_87d6) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_77fc((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_60ff::destroy_f2ce(*(*this).__alloc_, __tree_node_87d6::__get_value(__ptr));
        allocator_traits_60ff::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_77fc(right));
    }
}

impl __tree_2746___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_6a53) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_461b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_8f86::destroy_7b94(*(*this).__alloc_, __tree_node_6a53::__get_value(__ptr));
        allocator_traits_8f86::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_461b(right));
    }
}

impl __tree_f33f___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_d746) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_e4a6((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_9e19::destroy_11eb(*(*this).__alloc_, __tree_node_d746::__get_value(__ptr));
        allocator_traits_9e19::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_e4a6(right));
    }
}

impl __tree_bcbe___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_60e9) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_4f7a((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_50ee::destroy_pair_const_string_TimeTicks_0(
            *(*this).__alloc_,
            __tree_node_60e9::__get_value(__ptr),
        );
        allocator_traits_50ee::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_4f7a(right));
    }
}

impl __tree_daff___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_c5ae) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_a081((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_8a0a::destroy_0883(*(*this).__alloc_, __tree_node_c5ae::__get_value(__ptr));
        allocator_traits_8a0a::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_a081(right));
    }
}

impl __tree_1433___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_shared_ptr_Worker_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_a429((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_c483::destroy_shared_ptr_Worker_0(
            *(*this).__alloc_,
            __tree_node_shared_ptr_Worker_void_ptr::__get_value(__ptr),
        );
        allocator_traits_c483::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_a429(right));
    }
}

impl __tree_2746 {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_d522 {
    pub unsafe fn __find_equal_pair_string_ModuleType(
        this: *mut Self,
        __v: *const pair_string_ModuleType,
    ) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_f7df(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_9534::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_9534::call(&raw const comp, __v, __tree_node_be16::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_6e9c(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_f4b4((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_6e9c(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_f4b4((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_6e9c(nd), node_ptr);
            }
        }
    }
}

impl __tree_4bc3 {
    pub unsafe fn __find_equal_pair_string_ModuleType(
        this: *mut Self,
        __v: *const pair_string_ModuleType,
    ) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_3b35(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_ac30::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_ac30::call(&raw const comp, __v, __tree_node_87d6::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_f328(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_77fc((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_f328(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_77fc((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_f328(nd), node_ptr);
            }
        }
    }
}

impl __tree_2746 {
    pub unsafe fn __find_equal_pair_string_ScriptType(
        this: *mut Self,
        __v: *const pair_string_ScriptType,
    ) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_e7a2(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_3f1d::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_3f1d::call(&raw const comp, __v, __tree_node_6a53::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_006d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_461b((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_006d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_461b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_006d(nd), node_ptr);
            }
        }
    }
}

impl __tree_f33f {
    pub unsafe fn __find_equal_shared_ptr_Worker(this: *mut Self, __v: *const shared_ptr_Worker) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_c9a9(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_a463::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_a463::call(&raw const comp, *__v, __tree_node_d746::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_1f0b(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_e4a6((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_1f0b(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_e4a6((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_1f0b(nd), node_ptr);
            }
        }
    }
}

impl __tree_bcbe {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_4f56(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_71c2::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_71c2::call(&raw const comp, __v, __tree_node_60e9::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8060(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_4f7a((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8060(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_4f7a((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_8060(nd), node_ptr);
            }
        }
    }
}

impl __tree_daff {
    pub unsafe fn __find_equal_Isolate_ptr(this: *mut Self, __v: *const *mut Isolate) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_Isolate_ptr_1e2b(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_2e26::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_2e26::call(&raw const comp, __v, __tree_node_c5ae::__get_value(nd));
            if __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e236(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_a081((*nd).base.base.__left_);
            } else if __Cr___lazy_compare_result_less_Isolate_ptr_Isolate_ptr_8a243::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e236(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_a081((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e236(nd), node_ptr);
            }
        }
    }
}

impl __tree_1433 {
    pub unsafe fn __find_equal_shared_ptr_Worker(this: *mut Self, __v: *const shared_ptr_Worker) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_0eea(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_9a70::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_9a70::call(
                *__v,
                *__tree_node_shared_ptr_Worker_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_982e(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_a429((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_982e(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_a429((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_982e(nd), node_ptr);
            }
        }
    }
}

impl __tree_d522 {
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

impl __tree_4bc3 {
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

impl __tree_2746 {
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

impl __tree_f33f {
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

impl __tree_bcbe {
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

impl __tree_daff {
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

impl __tree_1433 {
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

impl __tree_d522 {
    pub unsafe fn __construct_node_7c26(this: *mut Self, __args: *mut pair_cfc1) -> unique_ptr_4622 {
        let na: *mut allocator_ebb0 = Self::__node_alloc(this);
        let mut h = unique_ptr_4622::new_0ecd(
            allocator_traits_b3f0::allocate(na, 1),
            __tree_node_destructor_ca1a::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ae3e(unique_ptr_4622::op_deref_3b5b(&raw const h), *na, __args);
        (*unique_ptr_4622::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_4bc3 {
    pub unsafe fn __construct_node_d10e(this: *mut Self, __args: *mut pair_b632) -> unique_ptr_474e {
        let na: *mut allocator_d320 = Self::__node_alloc(this);
        let mut h = unique_ptr_474e::new_45de(
            allocator_traits_60ff::allocate(na, 1),
            __tree_node_destructor_1998::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_efab(unique_ptr_474e::op_deref_7d9b(&raw const h), *na, __args);
        (*unique_ptr_474e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_2746 {
    pub unsafe fn __construct_node_1b5c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_pair_string_ScriptType_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_60e4 {
        let na: *mut allocator_6ad8 = Self::__node_alloc(this);
        let mut h = unique_ptr_60e4::new_5ef4(
            allocator_traits_8f86::allocate(na, 1),
            __tree_node_destructor_192d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_fc9c(unique_ptr_60e4::op_deref_043e(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_60e4::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_f33f {
    pub unsafe fn __construct_node_65fe(
        this: *mut Self,
        __args: *const shared_ptr_Worker,
        __args_2: *mut pair_Global_Context_Global_Function,
    ) -> unique_ptr_24fd {
        let na: *mut allocator_1706 = Self::__node_alloc(this);
        let mut h = unique_ptr_24fd::new_348a(
            allocator_traits_9e19::allocate(na, 1),
            __tree_node_destructor_dbac::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_57d1(unique_ptr_24fd::op_deref_70f3(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_24fd::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_bcbe {
    pub unsafe fn __construct_node_56cf(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple_TimeTicks_ref,
    ) -> unique_ptr_996c {
        let na: *mut allocator_0548 = Self::__node_alloc(this);
        let mut h = unique_ptr_996c::new_e3bc(
            allocator_traits_50ee::allocate(na, 1),
            __tree_node_destructor_87ef::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9884(unique_ptr_996c::op_deref_1d1a(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_996c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_32b9 {
    pub unsafe fn __construct_node_2c41(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_u32_ref_e6c8d,
        __args_3: *mut tuple,
    ) -> __Cr_unique_ptr_8323_18323 {
        let na: *mut allocator_cae8 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_8323_18323::new_cb1f(
            allocator_traits_6868::allocate(na, 1),
            __tree_node_destructor_2c43::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_fc2c(
            __Cr_unique_ptr_8323_18323::op_deref_3f6e(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*__Cr_unique_ptr_8323_18323::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_daff {
    pub unsafe fn __construct_node_8d9c(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_Isolate_ptr_ref_5cd55,
        __args_3: *mut tuple,
    ) -> unique_ptr_1a9f {
        let na: *mut allocator_ba54 = Self::__node_alloc(this);
        let mut h = unique_ptr_1a9f::new_5606(
            allocator_traits_8a0a::allocate(na, 1),
            __tree_node_destructor_a254::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_68eb(unique_ptr_1a9f::op_deref_7f01(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_1a9f::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_1433 {
    pub unsafe fn __construct_node_shared_ptr_Worker(
        this: *mut Self,
        __args: *mut shared_ptr_Worker,
    ) -> unique_ptr_4c1c {
        let na: *mut allocator_c3ac = Self::__node_alloc(this);
        let mut h = unique_ptr_4c1c::new_33f8(
            allocator_traits_c483::allocate(na, 1),
            __tree_node_destructor_b233::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2f60(unique_ptr_4c1c::op_deref_d993(&raw const h), *na, __args);
        (*unique_ptr_4c1c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_d522 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_be16) -> __tree_iterator_c53f {
        let mut r = __tree_iterator_c53f::new(__ptr);
        __tree_iterator_c53f::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_6400(__ptr),
        );
        r
    }
}

impl __tree_f33f {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_d746) -> __tree_iterator_a665 {
        let mut r = __tree_iterator_a665::new(__ptr);
        __tree_iterator_a665::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_9341(__ptr),
        );
        r
    }
}

impl __tree_bcbe {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_60e9) -> __tree_iterator_a414 {
        let mut r = __tree_iterator_a414::new(__ptr);
        __tree_iterator_a414::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_fa6b(__ptr),
        );
        r
    }
}

impl __tree_daff {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_c5ae) -> __tree_iterator_538c {
        let mut r = __tree_iterator_538c::new(__ptr);
        __tree_iterator_538c::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_862f(__ptr),
        );
        r
    }
}

impl __tree_1433 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node_shared_ptr_Worker_void_ptr,
    ) -> __tree_iterator_8861 {
        let mut r = __tree_iterator_8861::new(__ptr);
        __tree_iterator_8861::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_4595(__ptr),
        );
        r
    }
}

impl __tree_d522 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_2ee8) -> __tree_iterator_c53f {
        let np = __tree_const_iterator_2ee8::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_ebb0 = Self::__node_alloc(this);
        allocator_traits_b3f0::destroy_3dc6(
            *na,
            __tree_const_iterator_2ee8::op_deref(&raw const __p) as *mut pair_9589,
        );
        allocator_traits_b3f0::deallocate(na, np, 1);
        r
    }
}

impl __tree_f33f {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_05fa) -> __tree_iterator_a665 {
        let np = __tree_const_iterator_05fa::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_1706 = Self::__node_alloc(this);
        allocator_traits_9e19::destroy_11eb(
            *na,
            __tree_const_iterator_05fa::op_deref(&raw const __p) as *mut pair_ef31,
        );
        allocator_traits_9e19::deallocate(na, np, 1);
        r
    }
}

impl __tree_bcbe {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_a0aa) -> __tree_iterator_a414 {
        let np = __tree_const_iterator_a0aa::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_0548 = Self::__node_alloc(this);
        allocator_traits_50ee::destroy_pair_const_string_TimeTicks_0(
            *na,
            __tree_const_iterator_a0aa::op_deref(&raw const __p) as *mut pair_const_string_TimeTicks,
        );
        allocator_traits_50ee::deallocate(na, np, 1);
        r
    }
}

impl __tree_daff {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_094e) -> __tree_iterator_538c {
        let np = __tree_const_iterator_094e::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_ba54 = Self::__node_alloc(this);
        allocator_traits_8a0a::destroy_0883(
            *na,
            __tree_const_iterator_094e::op_deref(&raw const __p) as *mut pair_54d3,
        );
        allocator_traits_8a0a::deallocate(na, np, 1);
        r
    }
}

impl __tree_1433 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_33fb) -> __tree_iterator_8861 {
        let np = __tree_const_iterator_33fb::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_c3ac = Self::__node_alloc(this);
        allocator_traits_c483::destroy_shared_ptr_Worker_0(
            *na,
            __tree_const_iterator_33fb::op_deref(&raw const __p) as *mut shared_ptr_Worker,
        );
        allocator_traits_c483::deallocate(na, np, 1);
        r
    }
}

impl __tree_f33f {
    pub unsafe fn __erase_unique_shared_ptr_Worker(this: *mut Self, __k: *const shared_ptr_Worker) -> usize {
        let i = Self::find_shared_ptr_Worker(this, __k);
        if op_eq___tree_iterator_a665_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_05fa::new(i));
        1
    }
}

impl __tree_daff {
    pub unsafe fn __erase_unique_Isolate_ptr(this: *mut Self, __k: *const *mut Isolate) -> usize {
        let i = Self::find_Isolate_ptr(this, __k);
        if op_eq___tree_iterator_538c_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_094e::new(i));
        1
    }
}

impl __tree_1433 {
    pub unsafe fn __erase_unique_shared_ptr_Worker(this: *mut Self, __k: *const shared_ptr_Worker) -> usize {
        let i = Self::find_shared_ptr_Worker(this, __k);
        if op_eq___tree_iterator_8861_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_33fb::new(i));
        1
    }
}

impl __tree_d522 {
    pub unsafe fn __count_unique_pair_string_ModuleType(
        this: *const Self,
        __k: *const pair_string_ModuleType,
    ) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_f2ac::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_f2ac::call(&raw const comp, __k, __tree_node_be16::__get_value(rt_));
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __static_fancy_pointer_cast_f4b4((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __static_fancy_pointer_cast_f4b4((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}

impl __tree_4bc3 {
    pub unsafe fn __count_unique_pair_string_ModuleType(
        this: *const Self,
        __k: *const pair_string_ModuleType,
    ) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_1a85::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_1a85::call(&raw const comp, __k, __tree_node_87d6::__get_value(rt_));
            if comp_res.__Cr___less_const_c2864() {
                rt_ = __static_fancy_pointer_cast_77fc((*rt_).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                rt_ = __static_fancy_pointer_cast_77fc((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}
