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

use crate::lib::__memory::allocator::allocator_28b7;
use crate::lib::__memory::allocator_traits::allocator_traits_a5a6;
use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_b863, __static_fancy_pointer_cast_c4f8,
    pointer_traits_ee1e,
};
use crate::lib::__memory::unique_ptr::unique_ptr_f3c8;
use crate::lib::__tree::{
    __tree_6eee, __tree_balance_after_insert___tree_node_base_void_ptr_ptr,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_846b, __tree_min___tree_node_base_void_ptr_ptr,
    __tree_next_iter_70f5, __tree_node_2ade, __tree_node_base_void_ptr, __tree_node_destructor_f96f,
    __tree_prev_iter_dacf, __tree_remove___tree_node_base_void_ptr_ptr,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_552f, pair_const_string_usize, pair_e210};
use crate::lib::__utility::swap::swap_usize;
use crate::lib::map::__map_value_compare_string_5332;
use crate::lib::string::string;
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_29b7, __static_fancy_pointer_cast_f883,
};
use crate::src::copies::lib::__tree::{__tree_203a, __tree_const_iterator_663f};
use crate::src::copies::lib::__utility::pair::{pair_const_i32_usize, pair_i32_usize};
use crate::src::copies::lib::__utility::swap::{swap_aba2, swap_cf9f};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::copies::lib::__memory::allocator::{
    allocator_0ea3, allocator_9af6, allocator_9c56, allocator_ba38,
};
use crate::test_::cctest::copies::lib::__memory::allocator_traits::{
    allocator_traits_2295, allocator_traits_33f8, allocator_traits_5f22, allocator_traits_fffc,
};
use crate::test_::cctest::copies::lib::__memory::construct_at::{
    __construct_at_0981, __construct_at_1eba, __construct_at_e0e3, __construct_at_e47e, __construct_at_ea07,
};
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_1045, __static_fancy_pointer_cast_46a0, __static_fancy_pointer_cast_49b2,
    __static_fancy_pointer_cast_4d69, __static_fancy_pointer_cast_69a2, __static_fancy_pointer_cast_6f59,
    __static_fancy_pointer_cast_76be, __static_fancy_pointer_cast_7f84, __static_fancy_pointer_cast_84e6,
    __static_fancy_pointer_cast_8d03, __static_fancy_pointer_cast_a43b, __static_fancy_pointer_cast_ae17,
    __static_fancy_pointer_cast_e8eb, __static_fancy_pointer_cast_f651, __static_fancy_pointer_cast_f7a0,
    __static_fancy_pointer_cast_ff77,
};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::{
    unique_ptr_204b, unique_ptr_9bdb, unique_ptr_9ce7, unique_ptr_aa5e,
};
use crate::test_::cctest::copies::lib::__type_traits::make_transparent::{
    __as_transparent_const_void_ptr_e660, __as_transparent_i32_a555, __as_transparent_string_06cc,
    __as_transparent_string_598f,
};
use crate::test_::cctest::copies::lib::__utility::pair::{
    __Cr_pair_const_void_ptr_CodeEventEntry_1e306, __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6, pair_4420, pair_4dcc,
    pair_c6e2, pair_const_string_CcTest_ptr, pair_const_string_SymbolInfo, pair_ed71,
};
use crate::test_::cctest::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_const_void_ptr_a3ec, __try_key_extraction_i32_Lambda_Lambda_pair_i32_usize,
    __try_key_extraction_string_Lambda_43ef, __try_key_extraction_string_Lambda_6719,
    __try_key_extraction_string_Lambda_e4ff,
};
use crate::test_::cctest::copies::lib::map::{
    __lazy_synth_three_way_comparator_5bfa, __lazy_synth_three_way_comparator_7573,
    __lazy_synth_three_way_comparator_82aa, __lazy_synth_three_way_comparator_8b7d,
    __lazy_synth_three_way_comparator_aea8, __lazy_synth_three_way_comparator_eea0,
    __map_value_compare_const_void_ptr_ecd6, __map_value_compare_i32_4b36, __map_value_compare_string_407b,
    __map_value_compare_string_ed35, swap_i32_81f9, swap_string_cb02,
};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::common::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_9e62, __lazy_compare_result_less_f322,
};
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_5fd7 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node___value_type_i32_usize_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_0b6a {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_CcTest_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_98ed {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_SymbolInfo,
}

impl __tree_node_5fd7 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
        &raw mut (*this).__value_
    }
}

impl __tree_node___value_type_i32_usize_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_usize { &raw mut (*this).__value_ }
}

impl __tree_node_0b6a {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_CcTest_ptr { &raw mut (*this).__value_ }
}

impl __tree_node_98ed {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_SymbolInfo { &raw mut (*this).__value_ }
}

impl __tree_node_5fd7 {
    #[inline]
    pub unsafe fn ctor_4989(
        this: *mut Self,
        __na: allocator_9af6,
        __args: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_fffc::construct_f5f9(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node___value_type_i32_usize_void_ptr {
    #[inline]
    pub unsafe fn ctor_6be0(this: *mut Self, __na: allocator_9c56, __args: pair_i32_usize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_33f8::construct_6261(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_0b6a {
    #[inline]
    pub unsafe fn ctor_e768(this: *mut Self, __na: allocator_0ea3, __args: *mut string, __args_3: *mut *mut CcTest) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_5f22::construct_9e75(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_2ade {
    #[inline]
    pub unsafe fn ctor_b083(this: *mut Self, __na: allocator_28b7, __args: *mut pair_string_usize) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_a5a6::construct_6ed4(__na, Self::__Cr___get_value_90f44(this), __args);
    }
}

impl __tree_node_98ed {
    #[inline]
    pub unsafe fn ctor_80d3(
        this: *mut Self,
        __na: allocator_ba38,
        __args: *const string,
        __args_3: *mut RegexParser_SymbolInfo,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_2295::construct_09ad(__na, Self::__get_value(this), __args, __args_3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_b7f3 {
    pub __na_: *mut allocator_9af6,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_ed2d {
    pub __na_: *mut allocator_9c56,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_378b {
    pub __na_: *mut allocator_0ea3,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_1114 {
    pub __na_: *mut allocator_ba38,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_b7f3 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9af6, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_ed2d {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_9c56, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_378b {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_0ea3, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_1114 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ba38, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_b7f3 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_5fd7) {
        if (*this).__value_constructed {
            allocator_traits_fffc::destroy_3b33(*(*this).__na_, __tree_node_5fd7::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_fffc::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_ed2d {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node___value_type_i32_usize_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_33f8::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_378b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_0b6a) {
        if (*this).__value_constructed {
            allocator_traits_5f22::destroy_pair_const_string_CcTest_ptr_0(
                *(*this).__na_,
                __tree_node_0b6a::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_5f22::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_1114 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_98ed) {
        if (*this).__value_constructed {
            allocator_traits_2295::destroy_pair_const_string_SymbolInfo_0(
                *(*this).__na_,
                __tree_node_98ed::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_2295::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_72c6 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a890 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_7aa8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_5673 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_a890 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_usize {
        __tree_node___value_type_i32_usize_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_72c6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_a890 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_iterator_a890_ref(__x: __tree_iterator_a890, __y: __tree_iterator_a890) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_72c6, __y: __tree_iterator_72c6) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_ne___tree_iterator_a890_ref(__x: __tree_iterator_a890, __y: __tree_iterator_a890) -> bool {
    !op_eq___tree_iterator_a890_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_72c6, __y: __tree_iterator_72c6) -> bool { !op_eq(__x, __y) }

impl __tree_iterator_72c6 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_5fd7) -> Self { Self { __ptr_: __static_fancy_pointer_cast_7f84(__p) } }
}

impl __tree_iterator_a890 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_i32_usize_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_76be(__p) }
    }
}

impl __tree_iterator_7aa8 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_0b6a) -> Self { Self { __ptr_: __static_fancy_pointer_cast_e8eb(__p) } }
}

impl __tree_iterator_5673 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_98ed) -> Self { Self { __ptr_: __static_fancy_pointer_cast_84e6(__p) } }
}

impl __tree_iterator_72c6 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a890 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }

    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        __static_fancy_pointer_cast_6f59((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_b927 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_2511 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_4338 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_b076 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_b927 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_72c6) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_2511 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_a890) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_663f {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_846b) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_b927 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
        __tree_node_5fd7::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_4338 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_CcTest_ptr {
        __tree_node_0b6a::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_b076 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_SymbolInfo {
        __tree_node_98ed::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_4338 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_b076 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_b927 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __static_fancy_pointer_cast_b863(__tree_prev_iter_dacf((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_b927_ref(
    __x: __tree_const_iterator_b927,
    __y: __tree_const_iterator_b927,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_b076_ref(
    __x: __tree_const_iterator_b076,
    __y: __tree_const_iterator_b076,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_4338_ref(
    __x: __tree_const_iterator_4338,
    __y: __tree_const_iterator_4338,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_b076_ref(
    __x: __tree_const_iterator_b076,
    __y: __tree_const_iterator_b076,
) -> bool {
    !op_eq___tree_const_iterator_b076_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_4338_ref(
    __x: __tree_const_iterator_4338,
    __y: __tree_const_iterator_4338,
) -> bool {
    !op_eq___tree_const_iterator_4338_ref(__x, __y)
}

impl __tree_const_iterator_4338 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_0b6a) -> Self { Self { __ptr_: __static_fancy_pointer_cast_e8eb(__p) } }
}

impl __tree_const_iterator_b076 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_98ed) -> Self { Self { __ptr_: __static_fancy_pointer_cast_84e6(__p) } }
}

impl __tree_const_iterator_4338 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_b076 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_b927 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_5fd7 {
        __static_fancy_pointer_cast_8d03((*this).__ptr_)
    }
}

impl __tree_const_iterator_2511 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        __static_fancy_pointer_cast_6f59((*this).__ptr_)
    }
}

impl __tree_const_iterator_4338 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_0b6a {
        __static_fancy_pointer_cast_4d69((*this).__ptr_)
    }
}

impl __tree_const_iterator_b076 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_98ed {
        __static_fancy_pointer_cast_49b2((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bb4 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5b03 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0e0f {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_70e7 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9af6 { this as *mut allocator_9af6 }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_9c56 { this as *mut allocator_9c56 }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_0ea3 { this as *mut allocator_0ea3 }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ba38 { this as *mut allocator_ba38 }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_203a {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_const_void_ptr_ecd6 {
        this as *mut __map_value_compare_const_void_ptr_ecd6
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_4b36 {
        this as *mut __map_value_compare_i32_4b36
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_ed35 {
        this as *mut __map_value_compare_string_ed35
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_407b {
        this as *mut __map_value_compare_string_407b
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_const_void_ptr_ecd6 {
        this as *const __map_value_compare_const_void_ptr_ecd6
    }

    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_5fd7 {
        __static_fancy_pointer_cast_a43b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_i32_usize_void_ptr {
        __static_fancy_pointer_cast_1045((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_0b6a {
        __static_fancy_pointer_cast_ae17((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_98ed {
        __static_fancy_pointer_cast_69a2((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_const_void_ptr_ecd6) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_4b36) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_ed35) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_407b) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_72c6 {
        __tree_iterator_72c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_a890 {
        __tree_iterator_a890::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_4338 {
        __tree_const_iterator_4338::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_b076 {
        __tree_const_iterator_b076::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_72c6 {
        __tree_iterator_72c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a890 {
        __tree_iterator_a890::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_4338 {
        __tree_const_iterator_4338::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_b076 {
        __tree_const_iterator_b076::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn __emplace_unique_b9af(
        this: *mut Self,
        __args: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    ) -> pair_c6e2 {
        __try_key_extraction_const_void_ptr_a3ec(
            __tree_4bb4___emplace_unique_b9af_Lambda_1078 { this_: this },
            __tree_4bb4___emplace_unique_b9af_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn __emplace_unique_pair_i32_usize(this: *mut Self, __args: *mut pair_i32_usize) -> pair_4420 {
        __try_key_extraction_i32_Lambda_Lambda_pair_i32_usize(
            __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078 { this_: this },
            __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __emplace_unique_string_CcTest_ptr(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut CcTest,
    ) -> pair_4dcc {
        __try_key_extraction_string_Lambda_43ef(
            __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078 { this_: this },
            __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn __emplace_unique_pair_string_usize(this: *mut Self, __args: *mut pair_string_usize) -> pair_e210 {
        __try_key_extraction_string_Lambda_e4ff(
            __tree_6eee___emplace_unique_pair_string_usize_Lambda_1078 { this_: this },
            __tree_6eee___emplace_unique_pair_string_usize_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __emplace_unique_string_ref_SymbolInfo(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut RegexParser_SymbolInfo,
    ) -> pair_ed71 {
        __try_key_extraction_string_Lambda_6719(
            __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078 { this_: this },
            __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bb4___emplace_unique_b9af_Lambda_1078 {
    pub this_: *mut __tree_4bb4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6eee___emplace_unique_pair_string_usize_Lambda_1078 {
    pub this_: *mut __tree_6eee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078 {
    pub this_: *mut __tree_5b03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078 {
    pub this_: *mut __tree_70e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078 {
    pub this_: *mut __tree_0e0f,
}

impl __tree_4bb4___emplace_unique_b9af_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    ) -> pair_c6e2 {
        let mut parts = __tree_4bb4::__find_equal_const_void_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_a43b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_4bb4::__construct_node_4944((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_4bb4::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_f7a0(unique_ptr_aa5e::get(&raw const h)),
            );
            r = unique_ptr_aa5e::release(&raw mut h);
            inserted = true;
        }
        pair_c6e2::new_19bd(__tree_iterator_72c6::new(r), inserted)
    }
}

impl __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const i32, __args2: *mut pair_i32_usize) -> pair_4420 {
        let mut parts = __tree_5b03::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_1045(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_5b03::__construct_node_pair_i32_usize((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_5b03::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_46a0(unique_ptr_9bdb::get(&raw const h)),
            );
            r = unique_ptr_9bdb::release(&raw mut h);
            inserted = true;
        }
        pair_4420::new_5ad6(__tree_iterator_a890::new(r), inserted)
    }
}

impl __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut *mut CcTest,
    ) -> pair_4dcc {
        let mut parts = __tree_0e0f::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_ae17(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_0e0f::__construct_node_string_CcTest_ptr((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_0e0f::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_f651(unique_ptr_204b::get(&raw const h)),
            );
            r = unique_ptr_204b::release(&raw mut h);
            inserted = true;
        }
        pair_4dcc::new_784e(__tree_iterator_7aa8::new(r), inserted)
    }
}

impl __tree_6eee___emplace_unique_pair_string_usize_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const string, __args2: *mut pair_string_usize) -> pair_e210 {
        let mut parts = __tree_6eee::__Cr___find_equal_string_string_ref_1944_2dc97((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_29b7(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_6eee::__construct_node_pair_string_usize((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_6eee::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_ad9b1(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_f883(unique_ptr_f3c8::__Cr_get_const_aae89(&raw const h)),
            );
            r = unique_ptr_f3c8::__Cr_release_88d29(&raw mut h);
            inserted = true;
        }
        pair_e210::new_4e15(__tree_iterator_846b::__Cr_new___tree_node_2ade_ptr_62190(r), inserted)
    }
}

impl __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *mut RegexParser_SymbolInfo,
    ) -> pair_ed71 {
        let mut parts = __tree_70e7::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_69a2(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_70e7::__construct_node_string_ref_SymbolInfo((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_70e7::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_ff77(unique_ptr_9ce7::get(&raw const h)),
            );
            r = unique_ptr_9ce7::release(&raw mut h);
            inserted = true;
        }
        pair_ed71::new_c6e6(__tree_iterator_5673::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bb4___emplace_unique_b9af_Lambda_1090 {
    pub this_: *mut __tree_4bb4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_6eee___emplace_unique_pair_string_usize_Lambda_1090 {
    pub this_: *mut __tree_6eee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5b03___emplace_unique_pair_i32_usize_Lambda_1090 {
    pub this_: *mut __tree_5b03,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_70e7___emplace_unique_string_ref_SymbolInfo_Lambda_1090 {
    pub this_: *mut __tree_70e7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0e0f___emplace_unique_string_CcTest_ptr_Lambda_1090 {
    pub this_: *mut __tree_0e0f,
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn find_const_void_ptr(this: *mut Self, __key: *const *const rt::c_void) -> __tree_iterator_72c6 {
        let mut parts = Self::__find_equal_const_void_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_72c6::new(__static_fancy_pointer_cast_a43b(*match_))
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_a890 {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_a890::new(__static_fancy_pointer_cast_1045(*match_))
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn find_const_i8_ptr(this: *const Self, __key: *const *const i8) -> __tree_const_iterator_4338 {
        let mut parts = Self::__find_equal_const_i8_ptr_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_4338::new(__static_fancy_pointer_cast_ae17(*match_))
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn find_string(this: *const Self, __key: *const string) -> __tree_const_iterator_b076 {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_const_iterator_b076::new(__static_fancy_pointer_cast_69a2(*match_))
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_0_const_void_ptr(
        this: *const Self,
        __v: *const *const rt::c_void,
    ) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        let mut rt_ = Self::__root(this);
        let mut result = Self::__end_node_const(this);
        let comp = __lazy_synth_three_way_comparator_5bfa::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_5bfa::call(&raw const comp, __v, __tree_node_5fd7::__get_value(rt_));
            if __lazy_compare_result_9e62::__less(&raw const comp_res) {
                result = __static_fancy_pointer_cast_7f84(rt_);
                rt_ = __static_fancy_pointer_cast_a43b((*rt_).base.base.__left_);
            } else if __lazy_compare_result_9e62::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_a43b((*rt_).base.__right_);
            } else {
                return if !(*rt_).base.__right_.is_null() {
                    __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr((*rt_).base.__right_))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_const_void_ptr(
        this: *mut Self,
        __v: *const *const rt::c_void,
    ) -> __tree_iterator_72c6 {
        __tree_iterator_72c6::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__lower_upper_bound_unique_impl_0_const_void_ptr(this, __v),
        )
    }
}

impl __tree_0e0f {
    #[inline]
    pub unsafe fn __find_equal_const_i8_ptr_const(this: *const Self, __v: *const *const i8) -> pair_552f {
        Self::__find_equal_const_i8_ptr(this as *mut Self, __v)
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_4bb4 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_5fd7) {
        __tree_4bb4___tree_deleter::call(&mut __tree_4bb4___tree_deleter::new(this as *mut allocator_9af6), __nd);
    }
}

impl __tree_5b03 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_i32_usize_void_ptr) {
        __tree_5b03___tree_deleter::call(&mut __tree_5b03___tree_deleter::new(this as *mut allocator_9c56), __nd);
    }
}

impl __tree_70e7 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_98ed) {
        __tree_70e7___tree_deleter::call(&mut __tree_70e7___tree_deleter::new(this as *mut allocator_ba38), __nd);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4bb4___tree_deleter {
    pub __alloc_: *mut allocator_9af6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_5b03___tree_deleter {
    pub __alloc_: *mut allocator_9c56,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_70e7___tree_deleter {
    pub __alloc_: *mut allocator_ba38,
}

impl __tree_4bb4___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_9af6) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_5b03___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_9c56) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_70e7___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ba38) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_4bb4___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_5fd7) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_a43b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_fffc::destroy_3b33(*(*this).__alloc_, __tree_node_5fd7::__get_value(__ptr));
        allocator_traits_fffc::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_a43b(right));
    }
}

impl __tree_5b03___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_i32_usize_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_1045((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_33f8::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_1045(right));
    }
}

impl __tree_70e7___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_98ed) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_69a2((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_2295::destroy_pair_const_string_SymbolInfo_0(
            *(*this).__alloc_,
            __tree_node_98ed::__get_value(__ptr),
        );
        allocator_traits_2295::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_69a2(right));
    }
}

impl __tree_5b03 {
    pub unsafe fn swap(this: *mut Self, __t: *mut Self) {
        swap_cf9f(&raw mut (*this).__begin_node_, &raw mut (*__t).__begin_node_);
        swap_aba2(&raw mut (*this).__end_node_, &raw mut (*__t).__end_node_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__t).__size_);
        swap_i32_81f9(this as *mut __map_value_compare_i32_4b36, __t as *mut __map_value_compare_i32_4b36);
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left_).__parent_ = Self::__end_node(this);
        }
        if (*__t).__size_ == 0 {
            (*__t).__begin_node_ = Self::__end_node(__t);
        } else {
            (*(*Self::__end_node(__t)).__left_).__parent_ = Self::__end_node(__t);
        }
    }
}

impl __tree_6eee {
    pub unsafe fn swap(this: *mut Self, __t: *mut Self) {
        swap_cf9f(&raw mut (*this).__begin_node_, &raw mut (*__t).__begin_node_);
        swap_aba2(&raw mut (*this).__end_node_, &raw mut (*__t).__end_node_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__t).__size_);
        swap_string_cb02(this as *mut __map_value_compare_string_5332, __t as *mut __map_value_compare_string_5332);
        if (*this).__size_ == 0 {
            (*this).__begin_node_ = Self::__Cr___end_node_7483b(this);
        } else {
            (*(*Self::__Cr___end_node_7483b(this)).__left_).__parent_ = Self::__Cr___end_node_7483b(this);
        }
        if (*__t).__size_ == 0 {
            (*__t).__begin_node_ = Self::__Cr___end_node_7483b(__t);
        } else {
            (*(*Self::__Cr___end_node_7483b(__t)).__left_).__parent_ = Self::__Cr___end_node_7483b(__t);
        }
    }
}

impl __tree_4bb4 {
    pub unsafe fn __find_equal_const_void_ptr(this: *mut Self, __v: *const *const rt::c_void) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_const_void_ptr_e660(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_eea0::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_eea0::call(&raw const comp, __v, __tree_node_5fd7::__get_value(nd));
            if __lazy_compare_result_less_f322::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7f84(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_a43b((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_f322::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_7f84(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_a43b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_7f84(nd), node_ptr);
            }
        }
    }
}

impl __tree_5b03 {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_a555(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_8b7d::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_8b7d::call(
                &raw const comp,
                *__v,
                *__tree_node___value_type_i32_usize_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_76be(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_1045((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_76be(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_1045((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_76be(nd), node_ptr);
            }
        }
    }
}

impl __tree_0e0f {
    pub unsafe fn __find_equal_const_i8_ptr(this: *mut Self, __v: *const *const i8) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_598f(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_82aa::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_82aa::call(&raw const comp, *__v, __tree_node_0b6a::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e8eb(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_ae17((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e8eb(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_ae17((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e8eb(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_598f(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_aea8::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_aea8::call(&raw const comp, __v, __tree_node_0b6a::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e8eb(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_ae17((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e8eb(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_ae17((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e8eb(nd), node_ptr);
            }
        }
    }
}

impl __tree_70e7 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_06cc(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_7573::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_7573::call(&raw const comp, __v, __tree_node_98ed::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_84e6(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_69a2((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_84e6(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_69a2((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_84e6(nd), node_ptr);
            }
        }
    }
}

impl __tree_4bb4 {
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

impl __tree_5b03 {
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

impl __tree_0e0f {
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

impl __tree_70e7 {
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

impl __tree_4bb4 {
    pub unsafe fn __construct_node_4944(
        this: *mut Self,
        __args: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6,
    ) -> unique_ptr_aa5e {
        let na: *mut allocator_9af6 = Self::__node_alloc(this);
        let mut h = unique_ptr_aa5e::new_69a7(
            allocator_traits_fffc::allocate(na, 1),
            __tree_node_destructor_b7f3::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_ea07(unique_ptr_aa5e::op_deref_728d(&raw const h), *na, __args);
        (*unique_ptr_aa5e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_5b03 {
    pub unsafe fn __construct_node_pair_i32_usize(this: *mut Self, __args: *mut pair_i32_usize) -> unique_ptr_9bdb {
        let na: *mut allocator_9c56 = Self::__node_alloc(this);
        let mut h = unique_ptr_9bdb::new_9138(
            allocator_traits_33f8::allocate(na, 1),
            __tree_node_destructor_ed2d::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0981(unique_ptr_9bdb::op_deref_a963(&raw const h), *na, *__args);
        (*unique_ptr_9bdb::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_0e0f {
    pub unsafe fn __construct_node_string_CcTest_ptr(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut CcTest,
    ) -> unique_ptr_204b {
        let na: *mut allocator_0ea3 = Self::__node_alloc(this);
        let mut h = unique_ptr_204b::new_da02(
            allocator_traits_5f22::allocate(na, 1),
            __tree_node_destructor_378b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1eba(unique_ptr_204b::op_deref_b77a(&raw const h), *na, __args, __args_2);
        (*unique_ptr_204b::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_6eee {
    pub unsafe fn __construct_node_pair_string_usize(
        this: *mut Self,
        __args: *mut pair_string_usize,
    ) -> unique_ptr_f3c8 {
        let na: *mut allocator_28b7 = Self::__Cr___node_alloc_81274(this);
        let mut h = unique_ptr_f3c8::new_6629(
            allocator_traits_a5a6::__Cr_allocate_allocator_28b7_ref_usize_7ffef(na, 1),
            __tree_node_destructor_f96f::__Cr_new_allocator_28b7_ref_bool_03299(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e0e3(unique_ptr_f3c8::op_deref_186c(&raw const h), *na, __args);
        (*unique_ptr_f3c8::__Cr_get_deleter_b60f4(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_70e7 {
    pub unsafe fn __construct_node_string_ref_SymbolInfo(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut RegexParser_SymbolInfo,
    ) -> unique_ptr_9ce7 {
        let na: *mut allocator_ba38 = Self::__node_alloc(this);
        let mut h = unique_ptr_9ce7::new_8183(
            allocator_traits_2295::allocate(na, 1),
            __tree_node_destructor_1114::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e47e(unique_ptr_9ce7::op_deref_ae59(&raw const h), *na, __args, __args_2);
        (*unique_ptr_9ce7::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_4bb4 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_5fd7) -> __tree_iterator_72c6 {
        let mut r = __tree_iterator_72c6::new(__ptr);
        __tree_iterator_72c6::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_f7a0(__ptr),
        );
        r
    }
}

impl __tree_5b03 {
    pub unsafe fn __remove_node_pointer(
        this: *mut Self,
        __ptr: *mut __tree_node___value_type_i32_usize_void_ptr,
    ) -> __tree_iterator_a890 {
        let mut r = __tree_iterator_a890::new(__ptr);
        __tree_iterator_a890::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_46a0(__ptr),
        );
        r
    }
}

impl __tree_6eee {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_2ade) -> __tree_iterator_846b {
        let mut r = __tree_iterator_846b::__Cr_new___tree_node_2ade_ptr_62190(__ptr);
        __tree_iterator_846b::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__Cr___end_node_7483b(this)).__left_,
            __static_fancy_pointer_cast_f883(__ptr),
        );
        r
    }
}

impl __tree_4bb4 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_b927) -> __tree_iterator_72c6 {
        let np = __tree_const_iterator_b927::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_9af6 = Self::__node_alloc(this);
        allocator_traits_fffc::destroy_3b33(
            *na,
            __tree_const_iterator_b927::op_deref(&raw const __p) as *mut __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
        );
        allocator_traits_fffc::deallocate(na, np, 1);
        r
    }
}

impl __tree_5b03 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_2511) -> __tree_iterator_a890 {
        let np = __tree_const_iterator_2511::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_9c56 = Self::__node_alloc(this);
        allocator_traits_33f8::deallocate(na, np, 1);
        r
    }
}

impl __tree_6eee {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_663f) -> __tree_iterator_846b {
        let np = __tree_const_iterator_663f::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_28b7 = Self::__Cr___node_alloc_81274(this);
        allocator_traits_a5a6::__Cr_destroy_pair_const_string_usize_0_allocator_28b7_ref_pair_const_string_usize_ptr__a84de(*na, __tree_const_iterator_663f::op_deref(&raw const __p) as *mut pair_const_string_usize);
        allocator_traits_a5a6::__Cr_deallocate_allocator_28b7_ref___tree_node_2ade_ptr_usize_0c2b9(na, np, 1);
        r
    }
}

impl __tree_4bb4 {
    pub unsafe fn __erase_unique_const_void_ptr(this: *mut Self, __k: *const *const rt::c_void) -> usize {
        let i = Self::find_const_void_ptr(this, __k);
        if op_eq(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_b927::new(i));
        1
    }
}
