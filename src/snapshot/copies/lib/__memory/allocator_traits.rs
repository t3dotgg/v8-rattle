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

use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::tuple;
use crate::src::builtins::copies::lib::__memory::allocator::allocator_ef50;
use crate::src::builtins::copies::lib::__memory::allocator_traits::allocator_traits_4d06;
use crate::src::copies::lib::__utility::pair::{pair_const_i8_ptr_i32, pair_const_string_i32};
use crate::src::copies::lib::tuple::__Cr_tuple_u32_ref_08377;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::copies::lib::__hash_table::{__hash_node_base_9c0e, __hash_node_e202};
use crate::src::snapshot::copies::lib::__memory::allocator::{
    allocator_3dc3, allocator_4eb6, allocator_LabelInfo, allocator___list_node_RootIndex_void_ptr, allocator_bd55,
};
use crate::src::snapshot::copies::lib::__memory::construct_at::{
    __construct_at_207a, __construct_at_8aad, __construct_at_RootIndex_86db, __construct_at_d20e, __construct_at_e8f0,
    __destroy_at_LabelInfo, __destroy_at_pair_const_RootIndex_string, __destroy_at_pair_const_u32_list_RootIndex,
};
use crate::src::snapshot::copies::lib::__tree::__tree_node_8a31;
use crate::src::snapshot::copies::lib::__utility::pair::{pair_const_RootIndex_string, pair_const_u32_list_RootIndex};
use crate::src::snapshot::copies::lib::list::__list_node_RootIndex_void_ptr;
use crate::src::snapshot::copies::lib::tuple::tuple_RootIndex_ref;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_368e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_82d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ac24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_57e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_LabelInfo {
    pub _empty: u8,
}

impl allocator_traits_368e {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3dc3, __n: usize) -> *mut __hash_node_e202 {
        allocator_3dc3::allocate(__a, __n)
    }
}

impl allocator_traits_82d6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_bd55, __n: usize) -> *mut *mut __hash_node_base_9c0e {
        allocator_bd55::allocate(__a, __n)
    }
}

impl allocator_traits_ac24 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___list_node_RootIndex_void_ptr,
        __n: usize,
    ) -> *mut __list_node_RootIndex_void_ptr {
        allocator___list_node_RootIndex_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_57e8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4eb6, __n: usize) -> *mut __tree_node_8a31 {
        allocator_4eb6::allocate(__a, __n)
    }
}

impl allocator_traits_368e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3dc3, __p: *mut __hash_node_e202, __n: usize) {
        allocator_3dc3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_82d6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_bd55, __p: *mut *mut __hash_node_base_9c0e, __n: usize) {
        allocator_bd55::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ac24 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___list_node_RootIndex_void_ptr,
        __p: *mut __list_node_RootIndex_void_ptr,
        __n: usize,
    ) {
        allocator___list_node_RootIndex_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_57e8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4eb6, __p: *mut __tree_node_8a31, __n: usize) {
        allocator_4eb6::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_LabelInfo {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_LabelInfo, __p: *mut LabelInfo, __n: usize) {
        allocator_LabelInfo::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_368e {
    #[inline]
    pub unsafe fn construct_d272(
        p1: allocator_3dc3,
        __p: *mut pair_const_RootIndex_string,
        __args: piecewise_construct_t,
        __args_4: tuple_RootIndex_ref,
        __args_5: tuple,
    ) {
        __construct_at_e8f0(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_ac24 {
    #[inline]
    pub unsafe fn construct_RootIndex_RootIndex_ref_0(
        p1: allocator___list_node_RootIndex_void_ptr,
        __p: *mut RootIndex,
        __args: RootIndex,
    ) {
        __construct_at_RootIndex_86db(__p, __args);
    }
}

impl allocator_traits_4d06 {
    #[inline]
    pub unsafe fn construct_bd3e(
        p1: allocator_ef50,
        __p: *mut pair_const_string_i32,
        __args: *const i8,
        __args_4: *mut i32,
    ) {
        __construct_at_207a(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_4c09(
        p1: allocator_ef50,
        __p: *mut pair_const_string_i32,
        __args: *mut pair_const_i8_ptr_i32,
    ) {
        __construct_at_8aad(__p, __args);
    }
}

impl allocator_traits_57e8 {
    #[inline]
    pub unsafe fn construct_7297(
        p1: allocator_4eb6,
        __p: *mut pair_const_u32_list_RootIndex,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_08377,
        __args_5: tuple,
    ) {
        __construct_at_d20e(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_368e {
    #[inline]
    pub unsafe fn destroy_pair_const_RootIndex_string_0(p1: allocator_3dc3, __p: *mut pair_const_RootIndex_string) {
        __destroy_at_pair_const_RootIndex_string(__p);
    }
}

impl allocator_traits_57e8 {
    #[inline]
    pub unsafe fn destroy_pair_const_u32_list_RootIndex_0(p1: allocator_4eb6, __p: *mut pair_const_u32_list_RootIndex) {
        __destroy_at_pair_const_u32_list_RootIndex(__p);
    }
}

impl allocator_traits_allocator_LabelInfo {
    #[inline]
    pub unsafe fn destroy_LabelInfo_0(p1: allocator_LabelInfo, __p: *mut LabelInfo) { __destroy_at_LabelInfo(__p); }
}

impl allocator_traits_368e {
    #[inline]
    pub unsafe fn max_size_8fdd(p1: allocator_3dc3) -> usize { usize::MAX / size_of::<__hash_node_e202>() }
}

impl allocator_traits_82d6 {
    #[inline]
    pub unsafe fn max_size_be57(p1: allocator_bd55) -> usize { usize::MAX / size_of::<*mut __hash_node_base_9c0e>() }
}

impl allocator_traits_ac24 {
    #[inline]
    pub unsafe fn max_size_cb76(p1: allocator___list_node_RootIndex_void_ptr) -> usize {
        usize::MAX / size_of::<__list_node_RootIndex_void_ptr>()
    }
}

impl allocator_traits_57e8 {
    #[inline]
    pub unsafe fn max_size_19e1(p1: allocator_4eb6) -> usize { usize::MAX / size_of::<__tree_node_8a31>() }
}
