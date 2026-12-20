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
use crate::src::builtins::copies::lib::__hash_table::{__hash_node_base_df3f, __hash_node_e5e0};
use crate::src::builtins::copies::lib::__memory::allocator_traits::{
    allocator_traits_4d06, allocator_traits_8cad, allocator_traits_9466,
    allocator_traits_allocator_CodeAssemblerLabel_ptr, allocator_traits_allocator_unique_ptr_Block,
    allocator_traits_allocator_unique_ptr_Handler, allocator_traits_c1e5, allocator_traits_c74d, allocator_traits_d2f5,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__new::allocate::{
    __libcpp_allocate_043e, __libcpp_allocate_26d1, __libcpp_allocate_2be8, __libcpp_allocate_7571,
    __libcpp_allocate_CodeAssemblerLabel_ptr, __libcpp_allocate_bf07, __libcpp_allocate_unique_ptr_Block,
    __libcpp_allocate_unique_ptr_CodeAssemblerLabel, __libcpp_allocate_unique_ptr_Handler, __libcpp_deallocate_2af2,
    __libcpp_deallocate_5338, __libcpp_deallocate_92a9, __libcpp_deallocate_CodeAssemblerLabel_ptr,
    __libcpp_deallocate_e10b, __libcpp_deallocate_f4ad, __libcpp_deallocate_unique_ptr_Block,
    __libcpp_deallocate_unique_ptr_CodeAssemblerLabel, __libcpp_deallocate_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__tree::__tree_node___value_type_string_i32_void_ptr;
use crate::src::builtins::copies::lib::list::__list_node_CodeAssemblerLabel_void_ptr;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__tree::__tree_node_0dde;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9bfc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1f3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2192 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_88ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ef50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_CodeAssemblerLabel {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Block {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Handler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_CodeAssemblerLabel_ptr {
    pub _empty: u8,
}

impl allocator_9bfc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_e5e0 {
        if __n > allocator_traits_c1e5::max_size_dd5f(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_26d1(__n, align_of::<__hash_node_e5e0>())
    }
}

impl allocator_1f3e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_df3f {
        if __n > allocator_traits_c74d::max_size_951e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_2be8(__n, align_of::<*mut __hash_node_base_df3f>())
    }
}

impl allocator_2192 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
        if __n > allocator_traits_d2f5::max_size_b499(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7571(__n, align_of::<__list_node_CodeAssemblerLabel_void_ptr>())
    }
}

impl allocator_88ad {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_0dde {
        if __n > allocator_traits_9466::max_size_c885(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_bf07(__n, align_of::<__tree_node_0dde>())
    }
}

impl allocator_ef50 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_string_i32_void_ptr {
        if __n > allocator_traits_4d06::max_size_46ec(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_043e(__n, align_of::<__tree_node___value_type_string_i32_void_ptr>())
    }
}

impl allocator_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_CodeAssemblerLabel {
        if __n > allocator_traits_8cad::max_size_3dce(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_CodeAssemblerLabel(__n, align_of::<unique_ptr_CodeAssemblerLabel>())
    }
}

impl allocator_unique_ptr_Block {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Block {
        if __n > allocator_traits_allocator_unique_ptr_Block::max_size_allocator_unique_ptr_Block_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Block(__n, align_of::<unique_ptr_Block>())
    }
}

impl allocator_unique_ptr_Handler {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Handler {
        if __n > allocator_traits_allocator_unique_ptr_Handler::max_size_allocator_unique_ptr_Handler_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_Handler(__n, align_of::<unique_ptr_Handler>())
    }
}

impl allocator_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut CodeAssemblerLabel {
        if __n > allocator_traits_allocator_CodeAssemblerLabel_ptr::max_size_cba4(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_CodeAssemblerLabel_ptr(__n, align_of::<*mut CodeAssemblerLabel>())
    }
}

impl allocator_9bfc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_e5e0, __n: usize) {
        __libcpp_deallocate_92a9(__p, __n, align_of::<__hash_node_e5e0>());
    }
}

impl allocator_1f3e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_df3f, __n: usize) {
        __libcpp_deallocate_f4ad(__p, __n, align_of::<*mut __hash_node_base_df3f>());
    }
}

impl allocator_2192 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_CodeAssemblerLabel_void_ptr, __n: usize) {
        __libcpp_deallocate_2af2(__p, __n, align_of::<__list_node_CodeAssemblerLabel_void_ptr>());
    }
}

impl allocator_88ad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_0dde, __n: usize) {
        __libcpp_deallocate_e10b(__p, __n, align_of::<__tree_node_0dde>());
    }
}

impl allocator_ef50 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_string_i32_void_ptr, __n: usize) {
        __libcpp_deallocate_5338(__p, __n, align_of::<__tree_node___value_type_string_i32_void_ptr>());
    }
}

impl allocator_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_CodeAssemblerLabel, __n: usize) {
        __libcpp_deallocate_unique_ptr_CodeAssemblerLabel(__p, __n, align_of::<unique_ptr_CodeAssemblerLabel>());
    }
}

impl allocator_unique_ptr_Block {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Block, __n: usize) {
        __libcpp_deallocate_unique_ptr_Block(__p, __n, align_of::<unique_ptr_Block>());
    }
}

impl allocator_unique_ptr_Handler {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Handler, __n: usize) {
        __libcpp_deallocate_unique_ptr_Handler(__p, __n, align_of::<unique_ptr_Handler>());
    }
}

impl allocator_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut CodeAssemblerLabel, __n: usize) {
        __libcpp_deallocate_CodeAssemblerLabel_ptr(__p, __n, align_of::<*mut CodeAssemblerLabel>());
    }
}
