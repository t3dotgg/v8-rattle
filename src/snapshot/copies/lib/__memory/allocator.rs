// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::src::snapshot::copies::lib::__memory::allocator_traits::{allocator_traits_57e8, allocator_traits_ac24};
use crate::src::snapshot::copies::lib::__new::allocate::{
    __libcpp_allocate___list_node_RootIndex_void_ptr, __libcpp_allocate_dac8, __libcpp_deallocate_LabelInfo,
    __libcpp_deallocate___list_node_RootIndex_void_ptr, __libcpp_deallocate_ca09,
};
use crate::src::snapshot::copies::lib::__tree::__tree_node_8a31;
use crate::src::snapshot::copies::lib::list::__list_node_RootIndex_void_ptr;
use crate::src::snapshot::embedded::embedded_file_writer_interface::LabelInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_RootIndex_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4eb6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LabelInfo {
    pub _empty: u8,
}

impl allocator___list_node_RootIndex_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_RootIndex_void_ptr {
        if __n > allocator_traits_ac24::max_size_cb76(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___list_node_RootIndex_void_ptr(__n, align_of::<__list_node_RootIndex_void_ptr>())
    }
}

impl allocator_4eb6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_8a31 {
        if __n > allocator_traits_57e8::max_size_19e1(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_dac8(__n, align_of::<__tree_node_8a31>())
    }
}

impl allocator___list_node_RootIndex_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_RootIndex_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_RootIndex_void_ptr(__p, __n, align_of::<__list_node_RootIndex_void_ptr>());
    }
}

impl allocator_4eb6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_8a31, __n: usize) {
        __libcpp_deallocate_ca09(__p, __n, align_of::<__tree_node_8a31>());
    }
}

impl allocator_LabelInfo {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LabelInfo, __n: usize) {
        __libcpp_deallocate_LabelInfo(__p, __n, align_of::<LabelInfo>());
    }
}
