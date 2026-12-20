// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::lib::__memory::pointer_traits::{pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::src::snapshot::copies::lib::__hash_table::{__hash_node_base_9c0e, __hash_node_e202};
use crate::src::snapshot::copies::lib::__tree::__tree_node_8a31;
use crate::src::snapshot::copies::lib::__utility::pair::{pair_const_RootIndex_string, pair_const_u32_list_RootIndex};
use crate::src::snapshot::copies::lib::list::{__list_node_RootIndex_void_ptr, __list_node_base_RootIndex_void_ptr};
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_99fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_abb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_36c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_16f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_dec0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_RootIndex_string_ptr {
    pub _empty: u8,
}

impl pointer_traits_99fc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_9c0e) -> *mut __hash_node_base_9c0e { __r }
}

impl pointer_traits_abb5 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_RootIndex_void_ptr) -> *mut __list_node_RootIndex_void_ptr { __r }
}

impl pointer_traits_36c8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_RootIndex_void_ptr,
    ) -> *mut __list_node_base_RootIndex_void_ptr {
        __r
    }
}

impl pointer_traits_16f1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_8a31) -> *mut __tree_node_8a31 { __r }
}

impl pointer_traits_dec0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_u32_list_RootIndex) -> *mut pair_const_u32_list_RootIndex { __r }
}

impl pointer_traits_pair_const_RootIndex_string_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_RootIndex_string) -> *mut pair_const_RootIndex_string { __r }
}

#[inline]
pub unsafe fn __to_address_const_LabelInfo(__p: *const LabelInfo) -> *const LabelInfo { __p }

#[inline]
pub unsafe fn __to_address_1f69(__p: *mut __hash_node_e202) -> *mut __hash_node_e202 { __p }

#[inline]
pub unsafe fn __to_address_f360(__p: *mut *mut __hash_node_base_9c0e) -> *mut *mut __hash_node_base_9c0e { __p }

#[inline]
pub unsafe fn __to_address_LabelInfo(__p: *mut LabelInfo) -> *mut LabelInfo { __p }

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_489c(
    __p: *mut __tree_node_8a31,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9fe8(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_8a31 {
    if !__p.is_null() {
        pointer_traits_16f1::pointer_to(__p as *mut __tree_node_8a31)
    } else {
        std::ptr::null_mut::<__tree_node_8a31>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_1276(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_8a31 {
    if !__p.is_null() {
        pointer_traits_16f1::pointer_to(__p as *mut __tree_node_8a31)
    } else {
        std::ptr::null_mut::<__tree_node_8a31>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9aa6(__p: *mut __tree_node_8a31) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
