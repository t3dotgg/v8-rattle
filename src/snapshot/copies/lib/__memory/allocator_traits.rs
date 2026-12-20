// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__tree::{__tree_node_8a31, __tree_node___value_type_string_i32_void_ptr};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::list::list_RootIndex;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::src::snapshot::copies::lib::__memory::construct_at::{
    __construct_at_8aad, __construct_at_d20e, __destroy_at_LabelInfo, __destroy_at_pair_const_u32_list_RootIndex,
};
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

impl allocator_traits<allocator<__tree_node___value_type_string_i32_void_ptr>> {
    #[inline]
    pub unsafe fn construct_4c09(
        p1: allocator<__tree_node___value_type_string_i32_void_ptr>,
        __p: *mut pair<string, i32>,
        __args: *mut pair<*const i8, i32>,
    ) {
        __construct_at_8aad(__p, __args);
    }
}

impl allocator_traits<allocator<__tree_node_8a31>> {
    #[inline]
    pub unsafe fn construct_7297(
        p1: allocator<__tree_node_8a31>,
        __p: *mut pair<u32, list_RootIndex>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_d20e(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_u32_list_RootIndex_0(
        p1: allocator<__tree_node_8a31>,
        __p: *mut pair<u32, list_RootIndex>,
    ) {
        __destroy_at_pair_const_u32_list_RootIndex(__p);
    }
}

impl allocator_traits<allocator<LabelInfo>> {
    #[inline]
    pub unsafe fn destroy_LabelInfo_0(p1: allocator<LabelInfo>, __p: *mut LabelInfo) { __destroy_at_LabelInfo(__p); }
}
