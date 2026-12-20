// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::lib::__memory::allocator::{allocator, allocator_ef50};
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_8a31};
use crate::lib::__utility::pair::{pair, pair_const_string_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::list::{__list_node, __list_node_base, list_RootIndex};
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__value_type_string_i32;
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

// construct_at

#[inline]
pub unsafe fn construct_at_154b(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __na: allocator_ef50,
    __args: *const i8,
    __args_2: *mut i32,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    __Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::ctor_a531(
        __location, __na, __args, __args_2,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f5e2(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __na: allocator_ef50,
    __args: *mut pair<*const i8, i32>,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    __Cr___tree_node_c55ed::<__value_type_string_i32, pair_const_string_i32>::ctor_1071(__location, __na, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e53e(
    __location: *mut __tree_node_8a31,
    __na: allocator<__tree_node_8a31>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const u32>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_8a31 {
    __tree_node_8a31::ctor_cd24(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_fc37(
    __location: *mut pair_const_string_i32,
    __p: *mut pair<*const i8, i32>,
) -> *mut pair_const_string_i32 {
    pair_const_string_i32::ctor_const_i8_ptr_i32_0(__location, __p);
    __location
}

#[inline]
pub unsafe fn construct_at_0863(
    __location: *mut pair<u32, list_RootIndex>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const u32>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<u32, list_RootIndex> {
    pair::<u32, list_RootIndex>::ctor_u32_ref(__location, __pc, __first_args, __second_args);
    __location
}

#[inline]
pub unsafe fn construct_at_b9fd(
    __location: *mut CodeCommentsIterator,
    code_comments_start: usize,
    code_comments_size: u32,
) -> *mut CodeCommentsIterator {
    CodeCommentsIterator::ctor(__location, code_comments_start, code_comments_size);
    __location
}

#[inline]
pub unsafe fn __construct_at_4b85(
    __location: *mut __list_node<RootIndex>,
    __args: *mut __list_node_base<RootIndex>,
    __args_3: *mut __list_node_base<RootIndex>,
) -> *mut __list_node<RootIndex> {
    __Cr_construct_at_T_T_35_d9053::<__list_node<RootIndex>>(
        __location,
        __list_node::<RootIndex>::new___list_node_base_RootIndex_void_ptr_ptr(__args, __args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_496b(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __args: allocator_ef50,
    __args_3: *const i8,
    __args_4: *mut i32,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    construct_at_154b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_67dc(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32>,
    __args: allocator_ef50,
    __args_3: *mut pair<*const i8, i32>,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_i32, pair_const_string_i32> {
    construct_at_f5e2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8c3b(
    __location: *mut __tree_node_8a31,
    __args: allocator<__tree_node_8a31>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const u32>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_8a31 {
    construct_at_e53e(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_8aad(
    __location: *mut pair_const_string_i32,
    __args: *mut pair<*const i8, i32>,
) -> *mut pair_const_string_i32 {
    construct_at_fc37(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d20e(
    __location: *mut pair<u32, list_RootIndex>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const u32>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<u32, list_RootIndex> {
    construct_at_0863(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b4f0(
    __location: *mut CodeCommentsIterator,
    __args: usize,
    __args_3: u32,
) -> *mut CodeCommentsIterator {
    construct_at_b9fd(__location, __args, __args_3)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_pair_const_u32_list_RootIndex(__loc: *mut pair<u32, list_RootIndex>) {
    pair::<u32, list_RootIndex>::__Cr_dtor_231b7(__loc);
}

#[inline]
pub unsafe fn __destroy_at_LabelInfo(__loc: *mut LabelInfo) { LabelInfo::dtor(__loc); }
