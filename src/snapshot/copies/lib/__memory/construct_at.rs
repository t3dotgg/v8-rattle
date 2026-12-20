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

use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::builtins::copies::lib::__memory::allocator::allocator_ef50;
use crate::src::builtins::copies::lib::__tree::__tree_node___value_type_string_i32_void_ptr;
use crate::src::codegen::code_comments::CodeCommentsIterator;
use crate::src::copies::lib::__utility::pair::{pair_const_i8_ptr_i32, pair_const_string_i32};
use crate::src::copies::lib::tuple::__Cr_tuple_u32_ref_08377;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::copies::lib::__hash_table::__hash_node_e202;
use crate::src::snapshot::copies::lib::__memory::allocator::{allocator_3dc3, allocator_4eb6};
use crate::src::snapshot::copies::lib::__tree::__tree_node_8a31;
use crate::src::snapshot::copies::lib::__utility::pair::{pair_const_RootIndex_string, pair_const_u32_list_RootIndex};
use crate::src::snapshot::copies::lib::list::{__list_node_RootIndex_void_ptr, __list_node_base_RootIndex_void_ptr};
use crate::src::snapshot::copies::lib::tuple::tuple_RootIndex_ref;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

#[inline]
pub unsafe fn construct_at_dfa5(
    __location: *mut __hash_node_e202,
    __args: usize,
    __args_3: allocator_3dc3,
    __args_4: piecewise_construct_t,
    __args_5: tuple_RootIndex_ref,
    __args_6: tuple,
) -> *mut __hash_node_e202 {
    __hash_node_e202::ctor_34e3(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_a7ff(
    __location: *mut __list_node_RootIndex_void_ptr,
    __args: *mut __list_node_base_RootIndex_void_ptr,
    __args_3: *mut __list_node_base_RootIndex_void_ptr,
) -> *mut __list_node_RootIndex_void_ptr {
    rt::new_at(__location, __list_node_RootIndex_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_fea4(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: *const i8,
    __args_4: *mut i32,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    __tree_node___value_type_string_i32_void_ptr::ctor_a531(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_4e53(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: *mut pair_const_i8_ptr_i32,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    __tree_node___value_type_string_i32_void_ptr::ctor_1071(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ac11(
    __location: *mut __tree_node_8a31,
    __args: allocator_4eb6,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_u32_ref_08377,
    __args_5: tuple,
) -> *mut __tree_node_8a31 {
    __tree_node_8a31::ctor_cd24(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_bbf8(
    __location: *mut pair_const_string_i32,
    __args: *const i8,
    __args_3: *mut i32,
) -> *mut pair_const_string_i32 {
    pair_const_string_i32::ctor_i8_ptr_ref_i32_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4326(
    __location: *mut pair_const_string_i32,
    __args: *mut pair_const_i8_ptr_i32,
) -> *mut pair_const_string_i32 {
    pair_const_string_i32::ctor_const_i8_ptr_i32_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b568(
    __location: *mut pair_const_u32_list_RootIndex,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_08377,
    __args_4: tuple,
) -> *mut pair_const_u32_list_RootIndex {
    pair_const_u32_list_RootIndex::ctor_u32_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_9f45(
    __location: *mut pair_const_RootIndex_string,
    __args: piecewise_construct_t,
    __args_3: tuple_RootIndex_ref,
    __args_4: tuple,
) -> *mut pair_const_RootIndex_string {
    pair_const_RootIndex_string::ctor_RootIndex_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_57f3(
    __location: *mut CodeCommentsIterator,
    __args: usize,
    __args_3: u32,
) -> *mut CodeCommentsIterator {
    CodeCommentsIterator::ctor(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_RootIndex_d73d(__location: *mut RootIndex, __args: RootIndex) -> *mut RootIndex {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_967d(
    __location: *mut __hash_node_e202,
    __args: usize,
    __args_3: allocator_3dc3,
    __args_4: piecewise_construct_t,
    __args_5: tuple_RootIndex_ref,
    __args_6: tuple,
) -> *mut __hash_node_e202 {
    construct_at_dfa5(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4b85(
    __location: *mut __list_node_RootIndex_void_ptr,
    __args: *mut __list_node_base_RootIndex_void_ptr,
    __args_3: *mut __list_node_base_RootIndex_void_ptr,
) -> *mut __list_node_RootIndex_void_ptr {
    construct_at_a7ff(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_496b(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: *const i8,
    __args_4: *mut i32,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    construct_at_fea4(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_67dc(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: *mut pair_const_i8_ptr_i32,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    construct_at_4e53(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8c3b(
    __location: *mut __tree_node_8a31,
    __args: allocator_4eb6,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_u32_ref_08377,
    __args_5: tuple,
) -> *mut __tree_node_8a31 {
    construct_at_ac11(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_207a(
    __location: *mut pair_const_string_i32,
    __args: *const i8,
    __args_3: *mut i32,
) -> *mut pair_const_string_i32 {
    construct_at_bbf8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8aad(
    __location: *mut pair_const_string_i32,
    __args: *mut pair_const_i8_ptr_i32,
) -> *mut pair_const_string_i32 {
    construct_at_4326(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d20e(
    __location: *mut pair_const_u32_list_RootIndex,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_08377,
    __args_4: tuple,
) -> *mut pair_const_u32_list_RootIndex {
    construct_at_b568(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e8f0(
    __location: *mut pair_const_RootIndex_string,
    __args: piecewise_construct_t,
    __args_3: tuple_RootIndex_ref,
    __args_4: tuple,
) -> *mut pair_const_RootIndex_string {
    construct_at_9f45(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b4f0(
    __location: *mut CodeCommentsIterator,
    __args: usize,
    __args_3: u32,
) -> *mut CodeCommentsIterator {
    construct_at_57f3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_RootIndex_86db(__location: *mut RootIndex, __args: RootIndex) -> *mut RootIndex {
    construct_at_RootIndex_d73d(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_79e6(__loc: *mut __hash_node_e202) { __hash_node_e202::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_u32_list_RootIndex(__loc: *mut pair_const_u32_list_RootIndex) {
    pair_const_u32_list_RootIndex::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_RootIndex_string(__loc: *mut pair_const_RootIndex_string) {
    pair_const_RootIndex_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_LabelInfo(__loc: *mut LabelInfo) { LabelInfo::dtor(__loc); }
