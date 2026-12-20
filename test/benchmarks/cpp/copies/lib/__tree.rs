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

use crate::include::v8_persistent_handle::Global_ObjectTemplate;
use crate::lib::__memory::allocator::allocator_3c13;
use crate::lib::__memory::allocator_traits::allocator_traits_eb5f;
use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_b863, __static_fancy_pointer_cast_c4f8,
    pointer_traits_ee1e,
};
use crate::lib::__memory::unique_ptr::unique_ptr_473f;
use crate::lib::__tree::{
    __tree_2d39, __tree_balance_after_insert___tree_node_base_void_ptr_ptr, __tree_const_iterator_string_3d7e,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_98de, __tree_min___tree_node_base_void_ptr_ptr,
    __tree_next_iter_70f5, __tree_node_7f6d, __tree_node_base_void_ptr, __tree_node_destructor_de30,
    __tree_remove___tree_node_base_void_ptr_ptr,
};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_4f21, pair_552f};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_484e, __static_fancy_pointer_cast_fde3,
};
use crate::src::copies::lib::tuple::__Cr_tuple_i32_ref_7cb02;
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::{
    allocator_1715, allocator_2dd9, allocator_c034, allocator_e322,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator_traits::{
    allocator_traits_04c7, allocator_traits_6953, allocator_traits_8bed, allocator_traits_bfc0,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::construct_at::{
    __construct_at_046e, __construct_at_0d57, __construct_at_1804, __construct_at_4167, __construct_at_7473,
    __construct_at_9fc1, __construct_at_a105, __construct_at_e247,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0831, __static_fancy_pointer_cast_1743, __static_fancy_pointer_cast_2e4e,
    __static_fancy_pointer_cast_34b0, __static_fancy_pointer_cast_3b1d, __static_fancy_pointer_cast_3b6c,
    __static_fancy_pointer_cast_64e0, __static_fancy_pointer_cast_751a, __static_fancy_pointer_cast_7a65,
    __static_fancy_pointer_cast_7d25, __static_fancy_pointer_cast_819e, __static_fancy_pointer_cast_8687,
    __static_fancy_pointer_cast_925e, __static_fancy_pointer_cast_a999, __static_fancy_pointer_cast_adbf,
    __static_fancy_pointer_cast_e21b, pointer_traits_6d06, pointer_traits_bea7,
    pointer_traits_pair_const_string_Counter_ptr,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::{
    unique_ptr_305c, unique_ptr_3582, unique_ptr_4e76, unique_ptr_7dd3, unique_ptr_fd72,
};
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::make_transparent::{
    __as_transparent_30a6, __as_transparent_i32_5e55, __as_transparent_string_0f8d, __as_transparent_string_3c81,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::lazy_synth_three_way_comparator::__lazy_compare_result_less_1654;
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::{
    pair_4edf, pair_6126, pair_bfea, pair_const_i32_PerFamilyRunReports, pair_const_string_Counter,
    pair_const_string_CounterStat, pair_f7b1, pair_fc44,
};
use crate::test_::benchmarks::cpp::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_cfd3, __try_key_extraction_i32_Lambda_e418, __try_key_extraction_string_Lambda_012d,
    __try_key_extraction_string_Lambda_9672, __try_key_extraction_string_Lambda_c709,
    __try_key_extraction_string_Lambda_eb4d, __try_key_extraction_string_Lambda_fce6,
};
use crate::test_::benchmarks::cpp::copies::lib::map::{
    __lazy_synth_three_way_comparator_6e63, __lazy_synth_three_way_comparator_70d7,
    __lazy_synth_three_way_comparator_9861, __lazy_synth_three_way_comparator_cbef,
    __lazy_synth_three_way_comparator_dd4c, __map_value_compare_c509, __map_value_compare_i32_a547,
    __map_value_compare_string_7a42, __map_value_compare_string_cf6a,
};
use crate::third_party::google_benchmark_chrome::src::src::statistics::ComputeStats_CounterStat;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_1bea {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_6126,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_d867 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_PerFamilyRunReports,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_3459 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_CounterStat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_8d61 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_Counter,
}

impl __tree_node_1bea {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_6126 { &raw mut (*this).__value_ }
}

impl __tree_node_d867 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_PerFamilyRunReports { &raw mut (*this).__value_ }
}

impl __tree_node_3459 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_CounterStat { &raw mut (*this).__value_ }
}

impl __tree_node_8d61 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_Counter { &raw mut (*this).__value_ }
}

impl __tree_node_1bea {
    #[inline]
    pub unsafe fn ctor_233e(
        this: *mut Self,
        __na: allocator_e322,
        __args: *mut WrapperTypeInfo,
        __args_3: *mut Global_ObjectTemplate,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_04c7::construct_e79d(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_d867 {
    #[inline]
    pub unsafe fn ctor_5618(
        this: *mut Self,
        __na: allocator_1715,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_7cb02,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_6953::construct_d9da(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_3459 {
    #[inline]
    pub unsafe fn ctor_907d(
        this: *mut Self,
        __na: allocator_c034,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_8bed::construct_4676(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_3cfa(
        this: *mut Self,
        __na: allocator_c034,
        __args: *const string,
        __args_3: *mut ComputeStats_CounterStat,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_8bed::construct_377c(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_8d61 {
    #[inline]
    pub unsafe fn ctor_4026(this: *mut Self, __na: allocator_2dd9, __args: *const pair_const_string_Counter) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_bfc0::construct_734e(__na, Self::__get_value(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_10aa(
        this: *mut Self,
        __na: allocator_2dd9,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_string_ref_3e9f0,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_bfc0::construct_d7ea(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_7f6d {
    #[inline]
    pub unsafe fn ctor_d12e(this: *mut Self, __na: allocator_3c13, __args: *const string, __args_3: *const string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_eb5f::construct_908b(__na, Self::__Cr___get_value_2260e(this), __args, __args_3);
    }

    #[inline]
    pub unsafe fn ctor_9aec(this: *mut Self, __na: allocator_3c13, __args: *mut string, __args_3: *mut string) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_eb5f::construct_9088(__na, Self::__Cr___get_value_2260e(this), __args, __args_3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_34dd {
    pub __na_: *mut allocator_e322,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_39ed {
    pub __na_: *mut allocator_1715,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_f502 {
    pub __na_: *mut allocator_c034,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_30e2 {
    pub __na_: *mut allocator_2dd9,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_34dd {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_e322, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_39ed {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_1715, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_f502 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_c034, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_30e2 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_2dd9, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_34dd {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_1bea) {
        if (*this).__value_constructed {
            allocator_traits_04c7::destroy_5b0e(*(*this).__na_, __tree_node_1bea::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_04c7::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_39ed {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_d867) {
        if (*this).__value_constructed {
            allocator_traits_6953::destroy_0780(*(*this).__na_, __tree_node_d867::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_6953::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_f502 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_3459) {
        if (*this).__value_constructed {
            allocator_traits_8bed::destroy_pair_const_string_CounterStat_0(
                *(*this).__na_,
                __tree_node_3459::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_8bed::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_30e2 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_8d61) {
        if (*this).__value_constructed {
            allocator_traits_bfc0::destroy_pair_const_string_Counter_0(
                *(*this).__na_,
                __tree_node_8d61::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_bfc0::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_5fba {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_a382 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_c21f {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_d769 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_5fba {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_6126 { __tree_node_1bea::__get_value(Self::__get_np(this)) }
}

impl __tree_iterator_c21f {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_CounterStat {
        __tree_node_3459::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_d769 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_Counter {
        __tree_node_8d61::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_a382 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_PerFamilyRunReports {
        pointer_traits_6d06::pointer_to(__tree_node_d867::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_c21f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_CounterStat {
        pointer_traits_bea7::pointer_to(__tree_node_3459::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_d769 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_Counter {
        pointer_traits_pair_const_string_Counter_ptr::pointer_to(__tree_node_8d61::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_a382 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_c21f {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_d769 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_iterator_c21f_ref(__x: __tree_iterator_c21f, __y: __tree_iterator_c21f) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_5fba, __y: __tree_iterator_5fba) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_eq___tree_iterator_a382_ref(__x: __tree_iterator_a382, __y: __tree_iterator_a382) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_d769_ref(__x: __tree_iterator_d769, __y: __tree_iterator_d769) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_c21f, __y: __tree_iterator_c21f) -> bool {
    !op_eq___tree_iterator_c21f_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_d769_ref(__x: __tree_iterator_d769, __y: __tree_iterator_d769) -> bool {
    !op_eq___tree_iterator_d769_ref(__x, __y)
}

impl __tree_iterator_5fba {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_1bea) -> Self { Self { __ptr_: __static_fancy_pointer_cast_751a(__p) } }
}

impl __tree_iterator_a382 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_d867) -> Self { Self { __ptr_: __static_fancy_pointer_cast_3b1d(__p) } }
}

impl __tree_iterator_c21f {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_3459) -> Self { Self { __ptr_: __static_fancy_pointer_cast_819e(__p) } }
}

impl __tree_iterator_d769 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_8d61) -> Self { Self { __ptr_: __static_fancy_pointer_cast_e21b(__p) } }
}

impl __tree_iterator_5fba {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_a382 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_c21f {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_d769 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_5fba {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_1bea {
        __static_fancy_pointer_cast_0831((*this).__ptr_)
    }
}

impl __tree_iterator_a382 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_d867 {
        __static_fancy_pointer_cast_8687((*this).__ptr_)
    }
}

impl __tree_iterator_c21f {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_3459 {
        __static_fancy_pointer_cast_7a65((*this).__ptr_)
    }
}

impl __tree_iterator_d769 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_8d61 {
        __static_fancy_pointer_cast_1743((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_6edb {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_f38d {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_6edb {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_a382) -> Self { Self { __ptr_: __p.__ptr_ } }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_PerFamilyRunReports {
        __tree_node_d867::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_f38d {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_Counter {
        __tree_node_8d61::__get_value(Self::__get_np(this))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_string_3d7e {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let t = *this;
        Self::__Cr_op_inc_f5837(this);
        t
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_f38d_ref(
    __x: __tree_const_iterator_f38d,
    __y: __tree_const_iterator_f38d,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_f38d_ref(
    __x: __tree_const_iterator_f38d,
    __y: __tree_const_iterator_f38d,
) -> bool {
    !op_eq___tree_const_iterator_f38d_ref(__x, __y)
}

impl __tree_const_iterator_f38d {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_8d61) -> Self { Self { __ptr_: __static_fancy_pointer_cast_e21b(__p) } }

    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_6edb {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_d867 {
        __static_fancy_pointer_cast_8687((*this).__ptr_)
    }
}

impl __tree_const_iterator_f38d {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_8d61 {
        __static_fancy_pointer_cast_1743((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_28bb {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e2ee {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4626 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_e322 { this as *mut allocator_e322 }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_1715 { this as *mut allocator_1715 }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_c034 { this as *mut allocator_c034 }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_2dd9 { this as *mut allocator_2dd9 }

    #[inline]
    pub unsafe fn __node_alloc_const(this: *const Self) -> *const allocator_2dd9 { this as *const allocator_2dd9 }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_c509 { this as *mut __map_value_compare_c509 }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_a547 {
        this as *mut __map_value_compare_i32_a547
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_cf6a {
        this as *mut __map_value_compare_string_cf6a
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_7a42 {
        this as *mut __map_value_compare_string_7a42
    }

    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_string_7a42 {
        this as *const __map_value_compare_string_7a42
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_1bea {
        __static_fancy_pointer_cast_2e4e((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_d867 {
        __static_fancy_pointer_cast_34b0((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_3459 {
        __static_fancy_pointer_cast_7d25((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_8d61 {
        __static_fancy_pointer_cast_adbf((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_c509) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_a547) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_cf6a) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn ctor___map_value_compare_string_7a42_ref(this: *mut Self, __comp: __map_value_compare_string_7a42) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign___tree_b5b3_ref_b050a(this: *mut Self, __t: *mut Self) -> *mut Self {
        Self::__move_assign(this, __t, rt::zeroed!(true_type));
        this
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_c21f {
        __tree_iterator_c21f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_d769 {
        __tree_iterator_d769::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_f38d {
        __tree_const_iterator_f38d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_5fba {
        __tree_iterator_5fba::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_a382 {
        __tree_iterator_a382::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_c21f {
        __tree_iterator_c21f::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_d769 {
        __tree_iterator_d769::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_f38d {
        __tree_const_iterator_f38d::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn __emplace_unique_495c(
        this: *mut Self,
        __args: *mut *mut WrapperTypeInfo,
        __args_2: *mut Global_ObjectTemplate,
    ) -> pair_bfea {
        __try_key_extraction_cfd3(
            __tree_28bb___emplace_unique_495c_Lambda_1078 { this_: this },
            __tree_28bb___emplace_unique_495c_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn __emplace_unique_4e4b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut tuple,
    ) -> pair_fc44 {
        __try_key_extraction_i32_Lambda_e418(
            __tree_e2ee___emplace_unique_4e4b_Lambda_1078 { this_: this },
            __tree_e2ee___emplace_unique_4e4b_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn __emplace_unique_149b(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_4edf {
        __try_key_extraction_string_Lambda_c709(
            __tree_4626___emplace_unique_149b_Lambda_1078 { this_: this },
            __tree_4626___emplace_unique_149b_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_ref_CounterStat(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ComputeStats_CounterStat,
    ) -> pair_4edf {
        __try_key_extraction_string_Lambda_9672(
            __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078 { this_: this },
            __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __emplace_unique_d396(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> pair_f7b1 {
        __try_key_extraction_string_Lambda_fce6(
            __tree_b5b3___emplace_unique_d396_Lambda_1078 { this_: this },
            __tree_b5b3___emplace_unique_d396_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_2d39 {
    #[inline]
    pub unsafe fn __Cr___emplace_unique_string_ref_string_ref_string_ref_string_ref_1076_14c6f(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_eb4d(
            __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078 { this_: this },
            __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_string(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
    ) -> pair_4f21 {
        __try_key_extraction_string_Lambda_012d(
            __tree_2d39___emplace_unique_string_string_Lambda_1078 { this_: this },
            __tree_2d39___emplace_unique_string_string_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_string_string_Lambda_1078 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4626___emplace_unique_149b_Lambda_1078 {
    pub this_: *mut __tree_4626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078 {
    pub this_: *mut __tree_4626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___emplace_unique_d396_Lambda_1078 {
    pub this_: *mut __tree_b5b3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e2ee___emplace_unique_4e4b_Lambda_1078 {
    pub this_: *mut __tree_e2ee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_28bb___emplace_unique_495c_Lambda_1078 {
    pub this_: *mut __tree_28bb,
}

impl __tree_28bb___emplace_unique_495c_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut WrapperTypeInfo,
        __args2: *mut *mut WrapperTypeInfo,
        __args2_3: *mut Global_ObjectTemplate,
    ) -> pair_bfea {
        let mut parts = __tree_28bb::__find_equal_WrapperTypeInfo_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2e4e(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_28bb::__construct_node_3cc6((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_28bb::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_64e0(unique_ptr_305c::get(&raw const h)),
            );
            r = unique_ptr_305c::release(&raw mut h);
            inserted = true;
        }
        pair_bfea::new_f1a1(__tree_iterator_5fba::new(r), inserted)
    }
}

impl __tree_e2ee___emplace_unique_4e4b_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_7cb02,
        __args2_4: *mut tuple,
    ) -> pair_fc44 {
        let mut parts = __tree_e2ee::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_34b0(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_e2ee::__construct_node_b8d5((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_e2ee::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_a999(unique_ptr_fd72::get(&raw const h)),
            );
            r = unique_ptr_fd72::release(&raw mut h);
            inserted = true;
        }
        pair_fc44::new_eb77(__tree_iterator_a382::new(r), inserted)
    }
}

impl __tree_4626___emplace_unique_149b_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_4edf {
        let mut parts = __tree_4626::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_7d25(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_4626::__construct_node_1106((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_4626::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_925e(unique_ptr_7dd3::get(&raw const h)),
            );
            r = unique_ptr_7dd3::release(&raw mut h);
            inserted = true;
        }
        pair_4edf::new_09c3(__tree_iterator_c21f::new(r), inserted)
    }
}

impl __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *mut ComputeStats_CounterStat,
    ) -> pair_4edf {
        let mut parts = __tree_4626::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_7d25(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_4626::__construct_node_string_ref_CounterStat((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_4626::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_925e(unique_ptr_7dd3::get(&raw const h)),
            );
            r = unique_ptr_7dd3::release(&raw mut h);
            inserted = true;
        }
        pair_4edf::new_09c3(__tree_iterator_c21f::new(r), inserted)
    }
}

impl __tree_b5b3___emplace_unique_d396_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_string_ref_3e9f0,
        __args2_4: *mut tuple,
    ) -> pair_f7b1 {
        let mut parts = __tree_b5b3::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_adbf(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_b5b3::__construct_node_396d((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_b5b3::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_3b6c(unique_ptr_4e76::get(&raw const h)),
            );
            r = unique_ptr_4e76::release(&raw mut h);
            inserted = true;
        }
        pair_f7b1::new_a614(__tree_iterator_d769::new(r), inserted)
    }
}

impl __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *const string,
        __args2_3: *const string,
    ) -> pair_4f21 {
        let mut parts = __tree_2d39::__Cr___find_equal_string_string_ref_1944_efce9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_fde3(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_7700b(
                (*this).this_,
                __args2,
                __args2_3,
            );
            let ___h = rt::guard(&raw mut h);
            __tree_2d39::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_04609(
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

impl __tree_2d39___emplace_unique_string_string_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut string,
    ) -> pair_4f21 {
        let mut parts = __tree_2d39::__Cr___find_equal_string_string_ref_1944_efce9((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_fde3(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_2d39::__construct_node_string_string((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_2d39::__Cr___insert_node_at___tree_end_node___tree_node_base_void_ptr_ptr_p_04609(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_string_ref_string_ref_Lambda_1090 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_2d39___emplace_unique_string_string_Lambda_1090 {
    pub this_: *mut __tree_2d39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4626___emplace_unique_string_ref_CounterStat_Lambda_1090 {
    pub this_: *mut __tree_4626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4626___emplace_unique_149b_Lambda_1090 {
    pub this_: *mut __tree_4626,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___emplace_unique_d396_Lambda_1090 {
    pub this_: *mut __tree_b5b3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e2ee___emplace_unique_4e4b_Lambda_1090 {
    pub this_: *mut __tree_e2ee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_28bb___emplace_unique_495c_Lambda_1090 {
    pub this_: *mut __tree_28bb,
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn find_WrapperTypeInfo_ptr(
        this: *mut Self,
        __key: *const *mut WrapperTypeInfo,
    ) -> __tree_iterator_5fba {
        let mut parts = Self::__find_equal_WrapperTypeInfo_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_5fba::new(__static_fancy_pointer_cast_2e4e(*match_))
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_a382 {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_a382::new(__static_fancy_pointer_cast_34b0(*match_))
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_c21f {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_c21f::new(__static_fancy_pointer_cast_7d25(*match_))
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_d769 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_d769::new(__static_fancy_pointer_cast_adbf(*match_))
    }

    #[inline]
    pub unsafe fn find_i8_array(this: *const Self, __key: *const [i8; 17]) -> __tree_const_iterator_f38d {
        let mut parts = Self::__find_equal_i8_array_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_f38d::new(__static_fancy_pointer_cast_adbf(*match_))
    }

    #[inline]
    pub unsafe fn find_string_const(this: *const Self, __key: *const string) -> __tree_const_iterator_f38d {
        let mut parts = Self::__find_equal_string_const(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end_const(this);
        }
        __tree_const_iterator_f38d::new(__static_fancy_pointer_cast_adbf(*match_))
    }

    #[inline]
    pub unsafe fn __find_equal_i8_array_const(this: *const Self, __v: *const [i8; 17]) -> pair_552f {
        Self::__find_equal_i8_array(this as *mut Self, __v)
    }

    #[inline]
    pub unsafe fn __find_equal_string_const(this: *const Self, __v: *const string) -> pair_552f {
        Self::__find_equal_string(this as *mut Self, __v)
    }
}

impl __tree_28bb {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_1bea) {
        __tree_28bb___tree_deleter::call(&mut __tree_28bb___tree_deleter::new(this as *mut allocator_e322), __nd);
    }
}

impl __tree_e2ee {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_d867) {
        __tree_e2ee___tree_deleter::call(&mut __tree_e2ee___tree_deleter::new(this as *mut allocator_1715), __nd);
    }
}

impl __tree_4626 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_3459) {
        __tree_4626___tree_deleter::call(&mut __tree_4626___tree_deleter::new(this as *mut allocator_c034), __nd);
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_8d61) {
        __tree_b5b3___tree_deleter::call(&mut __tree_b5b3___tree_deleter::new(this as *mut allocator_2dd9), __nd);
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __t: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __t, rt::zeroed!(true_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __t: *mut Self, p2: true_type) {}

    #[inline]
    pub unsafe fn __assign_value_2295(__lhs: *mut pair_const_string_Counter, __rhs: *const pair_const_string_Counter) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        (*__lhs).second = (*__rhs).second;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_28bb___tree_deleter {
    pub __alloc_: *mut allocator_e322,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_e2ee___tree_deleter {
    pub __alloc_: *mut allocator_1715,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_4626___tree_deleter {
    pub __alloc_: *mut allocator_c034,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___tree_deleter {
    pub __alloc_: *mut allocator_2dd9,
}

impl __tree_28bb___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_e322) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_e2ee___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_1715) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_4626___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_c034) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_b5b3___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_2dd9) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_28bb___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_1bea) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_2e4e((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_04c7::destroy_5b0e(*(*this).__alloc_, __tree_node_1bea::__get_value(__ptr));
        allocator_traits_04c7::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_2e4e(right));
    }
}

impl __tree_e2ee___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_d867) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_34b0((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_6953::destroy_0780(*(*this).__alloc_, __tree_node_d867::__get_value(__ptr));
        allocator_traits_6953::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_34b0(right));
    }
}

impl __tree_4626___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_3459) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_7d25((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_8bed::destroy_pair_const_string_CounterStat_0(
            *(*this).__alloc_,
            __tree_node_3459::__get_value(__ptr),
        );
        allocator_traits_8bed::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_7d25(right));
    }
}

impl __tree_b5b3___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_8d61) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_adbf((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_bfc0::destroy_pair_const_string_Counter_0(
            *(*this).__alloc_,
            __tree_node_8d61::__get_value(__ptr),
        );
        allocator_traits_bfc0::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_adbf(right));
    }
}

impl __tree_b5b3 {
    // This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    // copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    // didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    // balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node_8d61,
        __construct: __tree_b5b3___copy_construct_tree_Lambda,
    ) -> *mut __tree_node_8d61 {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node_8d61>();
        }
        let mut new_node = __tree_b5b3___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node_8d61::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_3582::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_adbf((*__src).base.base.__left_),
                __construct,
            ),
            __tree_b5b3___tree_deleter::new(this as *mut allocator_2dd9),
        );
        let ___left = rt::guard(&raw mut left);
        let right = Self::__construct_from_tree_Lambda(
            this,
            __static_fancy_pointer_cast_adbf((*__src).base.__right_),
            __construct,
        );
        let new_node_ptr = unique_ptr_4e76::release(&raw mut new_node);
        (*new_node_ptr).base.__is_black_ = (*__src).base.__is_black_;
        (*new_node_ptr).base.base.__left_ = __static_fancy_pointer_cast_3b6c(unique_ptr_3582::release(&raw mut left));
        (*new_node_ptr).base.__right_ = __static_fancy_pointer_cast_3b6c(right);
        if !(*new_node_ptr).base.base.__left_.is_null() {
            (*(*new_node_ptr).base.base.__left_).__parent_ = __static_fancy_pointer_cast_e21b(new_node_ptr);
        }
        if !(*new_node_ptr).base.__right_.is_null() {
            (*(*new_node_ptr).base.__right_).__parent_ = __static_fancy_pointer_cast_e21b(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree(this: *mut Self, __src: *mut __tree_node_8d61) -> *mut __tree_node_8d61 {
        Self::__construct_from_tree_Lambda(this, __src, __tree_b5b3___copy_construct_tree_Lambda { this_: this })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___copy_construct_tree_Lambda {
    pub this_: *mut __tree_b5b3,
}

impl __tree_b5b3___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_string_Counter) -> unique_ptr_4e76 {
        __tree_b5b3::__construct_node_pair_const_string_Counter_ref((*this).this_, __val)
    }
}

impl __tree_b5b3 {
    #[inline]
    pub unsafe fn __assign_from_tree_Lambda_Lambda(
        this: *mut Self,
        __dest: *mut __tree_node_8d61,
        __src: *mut __tree_node_8d61,
        __assign: __tree_b5b3___copy_assign_tree_Lambda_1656,
        __construct_subtree: __tree_b5b3___copy_assign_tree_Lambda_1657,
    ) -> *mut __tree_node_8d61 {
        if __src.is_null() {
            Self::destroy(this, __dest);
            return std::ptr::null_mut::<__tree_node_8d61>();
        }
        __tree_b5b3___copy_assign_tree_Lambda_1656::call(
            &raw const __assign,
            __tree_node_8d61::__get_value(__dest),
            __tree_node_8d61::__get_value(__src),
        );
        (*__dest).base.__is_black_ = (*__src).base.__is_black_;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*__dest).base.base.__left_.is_null() {
            (*__dest).base.base.__left_ = __static_fancy_pointer_cast_3b6c(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_adbf((*__dest).base.base.__left_),
                __static_fancy_pointer_cast_adbf((*__src).base.base.__left_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.base.__left_.is_null() {
            let new_left = __tree_b5b3___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_adbf((*__src).base.base.__left_),
            );
            (*__dest).base.base.__left_ = __static_fancy_pointer_cast_3b6c(new_left);
            (*new_left).base.__parent_ = __static_fancy_pointer_cast_e21b(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*__dest).base.__right_.is_null() {
            (*__dest).base.__right_ = __static_fancy_pointer_cast_3b6c(Self::__assign_from_tree_Lambda_Lambda(
                this,
                __static_fancy_pointer_cast_adbf((*__dest).base.__right_),
                __static_fancy_pointer_cast_adbf((*__src).base.__right_),
                __assign,
                __construct_subtree,
            ));
        } else if !(*__src).base.__right_.is_null() {
            let new_right = __tree_b5b3___copy_assign_tree_Lambda_1657::call(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast_adbf((*__src).base.__right_),
            );
            (*__dest).base.__right_ = __static_fancy_pointer_cast_3b6c(new_right);
            (*new_right).base.__parent_ = __static_fancy_pointer_cast_e21b(__dest);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_assign_tree(
        this: *mut Self,
        __dest: *mut __tree_node_8d61,
        __src: *mut __tree_node_8d61,
    ) -> *mut __tree_node_8d61 {
        Self::__assign_from_tree_Lambda_Lambda(
            this,
            __dest,
            __src,
            __tree_b5b3___copy_assign_tree_Lambda_1656 { _empty: 0 },
            __tree_b5b3___copy_assign_tree_Lambda_1657 { this_: this },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___copy_assign_tree_Lambda_1656 {
    pub _empty: u8,
}

impl __tree_b5b3___copy_assign_tree_Lambda_1656 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *mut pair_const_string_Counter,
        __rhs: *const pair_const_string_Counter,
    ) {
        __tree_b5b3::__assign_value_2295(__lhs, __rhs);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_b5b3___copy_assign_tree_Lambda_1657 {
    pub this_: *mut __tree_b5b3,
}

impl __tree_b5b3___copy_assign_tree_Lambda_1657 {
    #[inline]
    pub unsafe fn call(this: *const Self, __nd: *mut __tree_node_8d61) -> *mut __tree_node_8d61 {
        __tree_b5b3::__copy_construct_tree((*this).this_, __nd)
    }
}

impl __tree_b5b3 {
    pub unsafe fn __Cr_op_assign___tree_b5b3_ref_d0129(this: *mut Self, __t: *const Self) -> *mut Self {
        if this as *const Self == __t {
            return this;
        }
        __map_value_compare_string_7a42::__Cr_op_assign___map_value_compare_string_7a42_ref_e0686(
            Self::value_comp(this),
            *Self::value_comp_const(__t),
        );
        if (*this).__size_ != 0 {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_3b6c(Self::__copy_assign_tree(this, Self::__root(this), Self::__root(__t)));
        } else {
            *Self::__root_ptr(this) =
                __static_fancy_pointer_cast_3b6c(Self::__copy_construct_tree(this, Self::__root(__t)));
            if !Self::__root(this).is_null() {
                (*Self::__root(this)).base.__parent_ = Self::__end_node(this);
            }
        }
        (*this).__begin_node_ = if !(*Self::__end_node(this)).__left_.is_null() {
            __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
                (*Self::__end_node(this)).__left_,
            ))
        } else {
            Self::__end_node(this)
        };
        (*this).__size_ = Self::size(__t);
        this
    }

    pub unsafe fn __Cr_ctor___tree_b5b3_ref_c34af(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        _ = allocator_traits_bfc0::select_on_container_copy_construction_f675(*Self::__node_alloc_const(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast_3b6c(Self::__copy_construct_tree(this, Self::__root(__t)));
        (*Self::__root(this)).base.__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
        ));
        (*this).__size_ = Self::size(__t);
    }

    pub unsafe fn __Cr_ctor___tree_b5b3_ref_6e92f(this: *mut Self, __t: *mut Self) {
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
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

    pub unsafe fn __move_assign(this: *mut Self, __t: *mut Self, p2: true_type) {
        Self::destroy(this, __static_fancy_pointer_cast_adbf((*Self::__end_node(this)).__left_));
        (*this).__begin_node_ = (*__t).__begin_node_;
        (*this).__end_node_ = (*__t).__end_node_;
        Self::__move_assign_alloc(this, __t);
        (*this).__size_ = (*__t).__size_;
        __map_value_compare_string_7a42::__Cr_op_assign___map_value_compare_string_7a42_ref_59c1b(
            this as *mut __map_value_compare_string_7a42,
            *(__t as *mut __map_value_compare_string_7a42),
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

    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_28bb {
    pub unsafe fn __find_equal_WrapperTypeInfo_ptr(this: *mut Self, __v: *const *mut WrapperTypeInfo) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_30a6(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_6e63::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_6e63::call(&raw const comp, __v, __tree_node_1bea::__get_value(nd));
            if __lazy_compare_result_less_1654::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_751a(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_2e4e((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_1654::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_751a(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_2e4e((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_751a(nd), node_ptr);
            }
        }
    }
}

impl __tree_e2ee {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_5e55(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_dd4c::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_dd4c::call(&raw const comp, *__v, __tree_node_d867::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3b1d(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_34b0((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_3b1d(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_34b0((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_3b1d(nd), node_ptr);
            }
        }
    }
}

impl __tree_4626 {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_0f8d(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_70d7::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_70d7::call(&raw const comp, __v, __tree_node_3459::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_819e(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_7d25((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_819e(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_7d25((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_819e(nd), node_ptr);
            }
        }
    }
}

impl __tree_b5b3 {
    pub unsafe fn __find_equal_i8_array(this: *mut Self, __v: *const [i8; 17]) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_3c81(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_cbef::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_cbef::call(&raw const comp, __v, __tree_node_8d61::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e21b(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_adbf((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e21b(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_adbf((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e21b(nd), node_ptr);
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
        let transparent = __as_transparent_string_3c81(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_9861::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_9861::call(&raw const comp, __v, __tree_node_8d61::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e21b(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_adbf((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_e21b(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_adbf((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_e21b(nd), node_ptr);
            }
        }
    }
}

impl __tree_28bb {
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

impl __tree_e2ee {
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

impl __tree_4626 {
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

impl __tree_b5b3 {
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

impl __tree_28bb {
    pub unsafe fn __construct_node_3cc6(
        this: *mut Self,
        __args: *mut *mut WrapperTypeInfo,
        __args_2: *mut Global_ObjectTemplate,
    ) -> unique_ptr_305c {
        let na: *mut allocator_e322 = Self::__node_alloc(this);
        let mut h = unique_ptr_305c::new_ae05(
            allocator_traits_04c7::allocate(na, 1),
            __tree_node_destructor_34dd::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_e247(unique_ptr_305c::op_deref_3724(&raw const h), *na, *__args, __args_2);
        (*unique_ptr_305c::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_e2ee {
    pub unsafe fn __construct_node_b8d5(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut tuple,
    ) -> unique_ptr_fd72 {
        let na: *mut allocator_1715 = Self::__node_alloc(this);
        let mut h = unique_ptr_fd72::new_1366(
            allocator_traits_6953::allocate(na, 1),
            __tree_node_destructor_39ed::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_046e(unique_ptr_fd72::op_deref_cc1a(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_fd72::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_4626 {
    pub unsafe fn __construct_node_1106(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_7dd3 {
        let na: *mut allocator_c034 = Self::__node_alloc(this);
        let mut h = unique_ptr_7dd3::new_f083(
            allocator_traits_8bed::allocate(na, 1),
            __tree_node_destructor_f502::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0d57(unique_ptr_7dd3::op_deref_6825(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_7dd3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_string_ref_CounterStat(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut ComputeStats_CounterStat,
    ) -> unique_ptr_7dd3 {
        let na: *mut allocator_c034 = Self::__node_alloc(this);
        let mut h = unique_ptr_7dd3::new_f083(
            allocator_traits_8bed::allocate(na, 1),
            __tree_node_destructor_f502::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_a105(unique_ptr_7dd3::op_deref_6825(&raw const h), *na, __args, __args_2);
        (*unique_ptr_7dd3::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_b5b3 {
    pub unsafe fn __construct_node_pair_const_string_Counter_ref(
        this: *mut Self,
        __args: *const pair_const_string_Counter,
    ) -> unique_ptr_4e76 {
        let na: *mut allocator_2dd9 = Self::__node_alloc(this);
        let mut h = unique_ptr_4e76::new_15d1(
            allocator_traits_bfc0::allocate(na, 1),
            __tree_node_destructor_30e2::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4167(unique_ptr_4e76::op_deref_23d1(&raw const h), *na, __args);
        (*unique_ptr_4e76::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_396d(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_string_ref_3e9f0,
        __args_3: *mut tuple,
    ) -> unique_ptr_4e76 {
        let na: *mut allocator_2dd9 = Self::__node_alloc(this);
        let mut h = unique_ptr_4e76::new_15d1(
            allocator_traits_bfc0::allocate(na, 1),
            __tree_node_destructor_30e2::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_9fc1(unique_ptr_4e76::op_deref_23d1(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_4e76::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_2d39 {
    pub unsafe fn __Cr___construct_node_string_ref_string_ref_string_ref_string_ref_2042_7700b(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_92d45(this);
        let mut h = unique_ptr_473f::new_880e(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_6660d(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_3f0c7(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_7473(unique_ptr_473f::op_deref_6b04(&raw const h), *na, __args, __args_2);
        (*unique_ptr_473f::__Cr_get_deleter_d7ba9(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_string_string(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
    ) -> unique_ptr_473f {
        let na: *mut allocator_3c13 = Self::__Cr___node_alloc_92d45(this);
        let mut h = unique_ptr_473f::new_880e(
            allocator_traits_eb5f::__Cr_allocate_allocator_3c13_ref_usize_6660d(na, 1),
            __tree_node_destructor_de30::__Cr_new_allocator_3c13_ref_bool_3f0c7(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_1804(unique_ptr_473f::op_deref_6b04(&raw const h), *na, __args, __args_2);
        (*unique_ptr_473f::__Cr_get_deleter_d7ba9(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_e2ee {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_d867) -> __tree_iterator_a382 {
        let mut r = __tree_iterator_a382::new(__ptr);
        __tree_iterator_a382::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_a999(__ptr),
        );
        r
    }

    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_6edb) -> __tree_iterator_a382 {
        let np = __tree_const_iterator_6edb::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_1715 = Self::__node_alloc(this);
        allocator_traits_6953::destroy_0780(
            *na,
            __tree_const_iterator_6edb::op_deref(&raw const __p) as *mut pair_const_i32_PerFamilyRunReports,
        );
        allocator_traits_6953::deallocate(na, np, 1);
        r
    }

    pub unsafe fn __erase_unique_i32(this: *mut Self, __k: *const i32) -> usize {
        let i = Self::find_i32(this, __k);
        if op_eq___tree_iterator_a382_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_6edb::new(i));
        1
    }
}
