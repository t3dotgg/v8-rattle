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

use crate::lib::__memory::allocator::allocator_13de;
use crate::lib::__memory::allocator_traits::allocator_traits_70da;
use crate::lib::__utility::pair::pair_const_usize_usize;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::copies::lib::__hash_table::{__hash_node_base_df3f, __hash_node_e5e0};
use crate::src::builtins::copies::lib::__memory::allocator::{
    allocator_1f3e, allocator_2192, allocator_88ad, allocator_9bfc, allocator_CodeAssemblerLabel_ptr, allocator_ef50,
    allocator_unique_ptr_Block, allocator_unique_ptr_CodeAssemblerLabel, allocator_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::construct_at::{
    __construct_at_1077, __construct_at_5e0e, __construct_at_7712, __construct_at_a664, __construct_at_c118,
    __construct_at_c90a, __construct_at_d548, __construct_at_e8c5, __construct_at_unique_ptr_Block_e8b1,
    __destroy_at_6941, __destroy_at_CodeAssemblerLabel, __destroy_at_unique_ptr_Block,
    __destroy_at_unique_ptr_CodeAssemblerLabel, __destroy_at_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__tree::__tree_node___value_type_string_i32_void_ptr;
use crate::src::builtins::copies::lib::__utility::pair::{pair_const_string_757d, pair_pair_usize_usize_bool};
use crate::src::builtins::copies::lib::list::__list_node_CodeAssemblerLabel_void_ptr;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__memory::allocator::{allocator_MachineRepresentation, allocator_pair_const_i8_ptr_i32};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_MachineRepresentation, allocator_traits_allocator_pair_const_i8_ptr_i32,
};
use crate::src::copies::lib::__memory::construct_at::{__construct_at_458e, __destroy_at_pair_const_string_i32};
use crate::src::copies::lib::__tree::__tree_node_0dde;
use crate::src::copies::lib::__utility::pair::{
    pair_const_i8_ptr_i32, pair_const_pair_usize_usize_bool, pair_const_string_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c1e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c74d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d2f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9466 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4d06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8cad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Block {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Handler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_CodeAssemblerLabel_ptr {
    pub _empty: u8,
}

impl allocator_traits_c1e5 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9bfc, __n: usize) -> *mut __hash_node_e5e0 {
        allocator_9bfc::allocate(__a, __n)
    }
}

impl allocator_traits_c74d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1f3e, __n: usize) -> *mut *mut __hash_node_base_df3f {
        allocator_1f3e::allocate(__a, __n)
    }
}

impl allocator_traits_d2f5 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2192, __n: usize) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
        allocator_2192::allocate(__a, __n)
    }
}

impl allocator_traits_9466 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_88ad, __n: usize) -> *mut __tree_node_0dde {
        allocator_88ad::allocate(__a, __n)
    }
}

impl allocator_traits_4d06 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ef50, __n: usize) -> *mut __tree_node___value_type_string_i32_void_ptr {
        allocator_ef50::allocate(__a, __n)
    }
}

impl allocator_traits_c1e5 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9bfc, __p: *mut __hash_node_e5e0, __n: usize) {
        allocator_9bfc::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c74d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1f3e, __p: *mut *mut __hash_node_base_df3f, __n: usize) {
        allocator_1f3e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d2f5 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2192, __p: *mut __list_node_CodeAssemblerLabel_void_ptr, __n: usize) {
        allocator_2192::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9466 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_88ad, __p: *mut __tree_node_0dde, __n: usize) {
        allocator_88ad::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4d06 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_ef50,
        __p: *mut __tree_node___value_type_string_i32_void_ptr,
        __n: usize,
    ) {
        allocator_ef50::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8cad {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_CodeAssemblerLabel,
        __p: *mut unique_ptr_CodeAssemblerLabel,
        __n: usize,
    ) {
        allocator_unique_ptr_CodeAssemblerLabel::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Block {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Block, __p: *mut unique_ptr_Block, __n: usize) {
        allocator_unique_ptr_Block::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Handler {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Handler, __p: *mut unique_ptr_Handler, __n: usize) {
        allocator_unique_ptr_Handler::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_CodeAssemblerLabel_ptr,
        __p: *mut *mut CodeAssemblerLabel,
        __n: usize,
    ) {
        allocator_CodeAssemblerLabel_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c1e5 {
    #[inline]
    pub unsafe fn construct_1cc8(
        p1: allocator_9bfc,
        __p: *mut pair_const_string_757d,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_1077(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn construct_f3b7(p1: allocator_13de, __p: *mut pair_const_usize_usize, __args: usize, __args_4: usize) {
        __construct_at_458e(__p, __args, __args_4);
    }
}

impl allocator_traits_d2f5 {
    #[inline]
    pub unsafe fn construct_9542(
        p1: allocator_2192,
        __p: *mut CodeAssemblerLabel,
        __args: *mut ArrayBuiltinsAssembler,
    ) {
        __construct_at_c118(__p, __args);
    }
}

impl allocator_traits_9466 {
    #[inline]
    pub unsafe fn construct_eb02(
        p1: allocator_88ad,
        __p: *mut pair_const_pair_usize_usize_bool,
        __args: *mut pair_pair_usize_usize_bool,
    ) {
        __construct_at_a664(__p, __args);
    }
}

impl allocator_traits_allocator_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn construct_d988(
        p1: allocator_pair_const_i8_ptr_i32,
        __p: *mut pair_const_i8_ptr_i32,
        __args: pair_const_i8_ptr_i32,
    ) {
        __construct_at_7712(__p, __args);
    }
}

impl allocator_traits_8cad {
    #[inline]
    pub unsafe fn construct_b5e6(
        p1: allocator_unique_ptr_CodeAssemblerLabel,
        __p: *mut unique_ptr_CodeAssemblerLabel,
        __args: *mut unique_ptr_CodeAssemblerLabel,
    ) {
        __construct_at_e8c5(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Block {
    #[inline]
    pub unsafe fn construct_unique_ptr_Block_3aa2(
        p1: allocator_unique_ptr_Block,
        __p: *mut unique_ptr_Block,
        __args: *mut unique_ptr_Block,
    ) {
        __construct_at_unique_ptr_Block_e8b1(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Handler {
    #[inline]
    pub unsafe fn construct_5aa4(
        p1: allocator_unique_ptr_Handler,
        __p: *mut unique_ptr_Handler,
        __args: *mut unique_ptr_Handler,
    ) {
        __construct_at_c90a(__p, __args);
    }
}

impl allocator_traits_allocator_MachineRepresentation {
    #[inline]
    pub unsafe fn construct_d082(
        p1: allocator_MachineRepresentation,
        __p: *mut MachineRepresentation,
        __args: MachineRepresentation,
    ) {
        __construct_at_5e0e(__p, __args);
    }
}

impl allocator_traits_allocator_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn construct_96f3(
        p1: allocator_CodeAssemblerLabel_ptr,
        __p: *mut *mut CodeAssemblerLabel,
        __args: *mut CodeAssemblerLabel,
    ) {
        __construct_at_d548(__p, __args);
    }
}

impl allocator_traits_c1e5 {
    #[inline]
    pub unsafe fn destroy_2546(p1: allocator_9bfc, __p: *mut pair_const_string_757d) { __destroy_at_6941(__p); }
}

impl allocator_traits_d2f5 {
    #[inline]
    pub unsafe fn destroy_CodeAssemblerLabel_0(p1: allocator_2192, __p: *mut CodeAssemblerLabel) {
        __destroy_at_CodeAssemblerLabel(__p);
    }
}

impl allocator_traits_4d06 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_i32_0(p1: allocator_ef50, __p: *mut pair_const_string_i32) {
        __destroy_at_pair_const_string_i32(__p);
    }
}

impl allocator_traits_8cad {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CodeAssemblerLabel_0(
        p1: allocator_unique_ptr_CodeAssemblerLabel,
        __p: *mut unique_ptr_CodeAssemblerLabel,
    ) {
        __destroy_at_unique_ptr_CodeAssemblerLabel(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Block {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Block_0(p1: allocator_unique_ptr_Block, __p: *mut unique_ptr_Block) {
        __destroy_at_unique_ptr_Block(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Handler {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Handler_0(p1: allocator_unique_ptr_Handler, __p: *mut unique_ptr_Handler) {
        __destroy_at_unique_ptr_Handler(__p);
    }
}

impl allocator_traits_c1e5 {
    #[inline]
    pub unsafe fn max_size_dd5f(p1: allocator_9bfc) -> usize { usize::MAX / size_of::<__hash_node_e5e0>() }
}

impl allocator_traits_c74d {
    #[inline]
    pub unsafe fn max_size_951e(p1: allocator_1f3e) -> usize { usize::MAX / size_of::<*mut __hash_node_base_df3f>() }
}

impl allocator_traits_d2f5 {
    #[inline]
    pub unsafe fn max_size_b499(p1: allocator_2192) -> usize {
        usize::MAX / size_of::<__list_node_CodeAssemblerLabel_void_ptr>()
    }
}

impl allocator_traits_9466 {
    #[inline]
    pub unsafe fn max_size_c885(p1: allocator_88ad) -> usize { usize::MAX / size_of::<__tree_node_0dde>() }
}

impl allocator_traits_4d06 {
    #[inline]
    pub unsafe fn max_size_46ec(p1: allocator_ef50) -> usize {
        usize::MAX / size_of::<__tree_node___value_type_string_i32_void_ptr>()
    }
}

impl allocator_traits_8cad {
    #[inline]
    pub unsafe fn max_size_3dce(p1: allocator_unique_ptr_CodeAssemblerLabel) -> usize {
        usize::MAX / size_of::<unique_ptr_CodeAssemblerLabel>()
    }
}

impl allocator_traits_allocator_unique_ptr_Block {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Block_0(p1: allocator_unique_ptr_Block) -> usize {
        usize::MAX / size_of::<unique_ptr_Block>()
    }
}

impl allocator_traits_allocator_unique_ptr_Handler {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Handler_0(p1: allocator_unique_ptr_Handler) -> usize {
        usize::MAX / size_of::<unique_ptr_Handler>()
    }
}

impl allocator_traits_allocator_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn max_size_cba4(p1: allocator_CodeAssemblerLabel_ptr) -> usize {
        usize::MAX / size_of::<*mut CodeAssemblerLabel>()
    }
}

impl allocator_traits_allocator_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_7af8(
        __a: allocator_pair_const_i8_ptr_i32,
    ) -> allocator_pair_const_i8_ptr_i32 {
        __a
    }
}
