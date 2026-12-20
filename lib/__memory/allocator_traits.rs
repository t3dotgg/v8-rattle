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

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_9506, __hash_node_base_9383, __hash_node_base___hash_node_string_void_ptr_ptr,
    __hash_node_base___hash_node_usize_void_ptr_ptr, __hash_node_base_db03, __hash_node_string_void_ptr,
    __hash_node_usize_void_ptr,
};
use crate::lib::__memory::allocator::{
    allocator_0e5e, allocator_13de, allocator_28b7, allocator_2c4f, allocator_3095, allocator_3c13, allocator_689d,
    allocator_9f89, allocator_AlignedType_8, allocator_MemoryRegion, allocator_Payload, allocator_SharedLibraryAddress,
    allocator_SourceLocation, allocator___hash_node_string_void_ptr, allocator___hash_node_usize_void_ptr,
    allocator___tree_node_Region_ptr_void_ptr, allocator___tree_node_string_void_ptr, allocator_a829, allocator_i32,
    allocator_i8, allocator_pair_string_string, allocator_string, allocator_string_ptr, allocator_usize,
};
use crate::lib::__memory::construct_at::{
    __Cr___construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_42_24cd8,
    __Cr___construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_42_4aab8, __construct_at_37c0,
    __construct_at_3d76, __construct_at_4817, __construct_at_6d09, __construct_at_MemoryRegion_ab19,
    __construct_at_Payload_Payload_Payload_ptr, __construct_at_Payload_Payload_ref_Payload_ptr,
    __construct_at_Region_ptr_5c28, __construct_at_SourceLocation_0b22, __construct_at_SourceLocation_76e4,
    __destroy_at_Payload, __destroy_at_SharedLibraryAddress, __destroy_at_d9c8, __destroy_at_pair_const_string_string,
    __destroy_at_pair_const_string_usize, __destroy_at_pair_string_string, __destroy_at_string,
};
use crate::lib::__tree::{
    __tree_node_2ade, __tree_node_6122, __tree_node_7f6d, __tree_node_Region_ptr_void_ptr, __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{
    pair_const_string_4bbf, pair_const_string_string, pair_const_string_usize, pair_const_usize_usize,
    pair_string_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::region_allocator::RegionAllocator_Region;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType_8;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocation_result_i8_ptr {
    pub ptr: *mut i8,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocation_result_i32_ptr {
    pub ptr: *mut i32,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SourceLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AlignedType_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Payload {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b7ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_77e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_70da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5957 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a3ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_30de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7034 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a8ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3d58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c77b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_eb5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8784 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a5a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5304 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_424e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_MemoryRegion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SharedLibraryAddress {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_i32 {
    pub _empty: u8,
}

impl allocator_traits_allocator_SourceLocation {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_SourceLocation, __n: usize) -> *mut SourceLocation {
        allocator_SourceLocation::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_AlignedType_8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_AlignedType_8, __n: usize) -> *mut AlignedType_8 {
        allocator_AlignedType_8::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Payload {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Payload, __n: usize) -> *mut Payload {
        allocator_Payload::allocate(__a, __n)
    }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_13de_ref_usize_9cfec(
        __a: *mut allocator_13de,
        __n: usize,
    ) -> *mut __hash_node_9506 {
        allocator_13de::__Cr_allocate_usize_6b1ae(__a, __n)
    }
}

impl allocator_traits_a3ca {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___hash_node_usize_void_ptr,
        __n: usize,
    ) -> *mut __hash_node_usize_void_ptr {
        allocator___hash_node_usize_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_a8ed {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_a829_ref_usize_d065c(
        __a: *mut allocator_a829,
        __n: usize,
    ) -> *mut *mut __hash_node_base_9383 {
        allocator_a829::__Cr_allocate_usize_02e19(__a, __n)
    }
}

impl allocator_traits_c77b {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_689d,
        __n: usize,
    ) -> *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr {
        allocator_689d::allocate(__a, __n)
    }
}

impl allocator_traits_8784 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9f89, __n: usize) -> *mut __tree_node_6122 {
        allocator_9f89::allocate(__a, __n)
    }
}

impl allocator_traits_424e {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_Region_ptr_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_Region_ptr_void_ptr {
        allocator___tree_node_Region_ptr_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn allocate_at_least_allocator_i8(__alloc: *mut allocator_i8, __n: usize) -> allocation_result_i8_ptr {
        rt::ok!(allocator_i8::allocate_at_least(__alloc, __n))
    }
}

impl allocator_traits_allocator_i32 {
    #[inline]
    pub unsafe fn allocate_at_least_allocator_i32(
        __alloc: *mut allocator_i32,
        __n: usize,
    ) -> allocation_result_i32_ptr {
        allocator_i32::allocate_at_least(__alloc, __n)
    }
}

impl allocator_traits_allocator_SourceLocation {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SourceLocation, __p: *mut SourceLocation, __n: usize) {
        allocator_SourceLocation::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AlignedType_8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AlignedType_8, __p: *mut AlignedType_8, __n: usize) {
        allocator_AlignedType_8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Payload {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Payload, __p: *mut Payload, __n: usize) {
        allocator_Payload::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_i8_ref_i8_ptr_usize_50dc2(
        __a: *mut allocator_i8,
        __p: *mut i8,
        __n: usize,
    ) {
        allocator_i8::__Cr_deallocate_i8_ptr_usize_ce1ab(__a, __p, __n);
    }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_0e5e_ref___hash_node_459f_ptr_usize_f4ff0(
        __a: *mut allocator_0e5e,
        __p: *mut __hash_node_459f,
        __n: usize,
    ) {
        allocator_0e5e::__Cr_deallocate___hash_node_459f_ptr_usize_c0a35(__a, __p, __n);
    }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_13de_ref___hash_node_9506_ptr_usize_7a9cb(
        __a: *mut allocator_13de,
        __p: *mut __hash_node_9506,
        __n: usize,
    ) {
        allocator_13de::__Cr_deallocate___hash_node_9506_ptr_usize_44b72(__a, __p, __n);
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_13de_ref___hash_node_9506_ptr_usize_f5d87(
        __a: *mut allocator_13de,
        __p: *mut __hash_node_9506,
        __n: usize,
    ) {
        allocator_13de::__Cr_deallocate___hash_node_9506_ptr_usize_87a88(__a, __p, __n);
    }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator___hash_node_string_void_ptr_ref___has_f9af2(
        __a: *mut allocator___hash_node_string_void_ptr,
        __p: *mut __hash_node_string_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_string_void_ptr::__Cr_deallocate___hash_node_string_void_ptr_ptr_usize_60b1d(
            __a, __p, __n,
        );
    }
}

impl allocator_traits_a3ca {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___hash_node_usize_void_ptr,
        __p: *mut __hash_node_usize_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_usize_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_30de {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_2c4f_ref___hash_node_base_db03_ptr_pt_3a7ec(
        __a: *mut allocator_2c4f,
        __p: *mut *mut __hash_node_base_db03,
        __n: usize,
    ) {
        allocator_2c4f::__Cr_deallocate___hash_node_base_db03_ptr_ptr_usize_85857(__a, __p, __n);
    }
}

impl allocator_traits_a8ed {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_a829_ref___hash_node_base_9383_ptr_pt_dc38d(
        __a: *mut allocator_a829,
        __p: *mut *mut __hash_node_base_9383,
        __n: usize,
    ) {
        allocator_a829::__Cr_deallocate___hash_node_base_9383_ptr_ptr_usize_004a7(__a, __p, __n);
    }

    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_a829_ref___hash_node_base_9383_ptr_pt_54aca(
        __a: *mut allocator_a829,
        __p: *mut *mut __hash_node_base_9383,
        __n: usize,
    ) {
        allocator_a829::__Cr_deallocate___hash_node_base_9383_ptr_ptr_usize_cfb86(__a, __p, __n);
    }
}

impl allocator_traits_3d58 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_3095_ref___hash_node_base___hash_node_a3b8f(
        __a: *mut allocator_3095,
        __p: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
        __n: usize,
    ) {
        allocator_3095::__Cr_deallocate___hash_node_base___hash_node_string_void_ptr_pt_3d068(__a, __p, __n);
    }
}

impl allocator_traits_c77b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_689d,
        __p: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
        __n: usize,
    ) {
        allocator_689d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_3c13_ref___tree_node_7f6d_ptr_usize_b3e9a(
        __a: *mut allocator_3c13,
        __p: *mut __tree_node_7f6d,
        __n: usize,
    ) {
        allocator_3c13::__Cr_deallocate___tree_node_7f6d_ptr_usize_7b8c2(__a, __p, __n);
    }
}

impl allocator_traits_8784 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9f89, __p: *mut __tree_node_6122, __n: usize) {
        allocator_9f89::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a5a6 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_28b7_ref___tree_node_2ade_ptr_usize_6b5d3(
        __a: *mut allocator_28b7,
        __p: *mut __tree_node_2ade,
        __n: usize,
    ) {
        allocator_28b7::__Cr_deallocate___tree_node_2ade_ptr_usize_ce045(__a, __p, __n);
    }
}

impl allocator_traits_5304 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator___tree_node_string_void_ptr_ref___tre_5808c(
        __a: *mut allocator___tree_node_string_void_ptr,
        __p: *mut __tree_node_string_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_string_void_ptr::__Cr_deallocate___tree_node_string_void_ptr_ptr_usize_b0c72(
            __a, __p, __n,
        );
    }
}

impl allocator_traits_424e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_Region_ptr_void_ptr,
        __p: *mut __tree_node_Region_ptr_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_Region_ptr_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_pair_string_string_ref_pair_string_st_bac65(
        __a: *mut allocator_pair_string_string,
        __p: *mut pair_string_string,
        __n: usize,
    ) {
        allocator_pair_string_string::__Cr_deallocate_pair_string_string_ptr_usize_5de66(__a, __p, __n);
    }
}

impl allocator_traits_allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_string_ptr_ref_string_ptr_ptr_usize_7605b(
        __a: *mut allocator_string_ptr,
        __p: *mut *mut string,
        __n: usize,
    ) {
        allocator_string_ptr::__Cr_deallocate_string_ptr_ptr_usize_e6357(__a, __p, __n);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_string_ref_string_ptr_usize_77d68(
        __a: *mut allocator_string,
        __p: *mut string,
        __n: usize,
    ) {
        allocator_string::__Cr_deallocate_string_ptr_usize_79aa0(__a, __p, __n);
    }
}

impl allocator_traits_allocator_usize {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_usize_ref_usize_ptr_usize_8cbd5(
        __a: *mut allocator_usize,
        __p: *mut usize,
        __n: usize,
    ) {
        allocator_usize::__Cr_deallocate_usize_ptr_usize_67645(__a, __p, __n);
    }
}

impl allocator_traits_allocator_MemoryRegion {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_MemoryRegion, __p: *mut MemoryRegion, __n: usize) {
        allocator_MemoryRegion::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SharedLibraryAddress {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SharedLibraryAddress, __p: *mut OS_SharedLibraryAddress, __n: usize) {
        allocator_SharedLibraryAddress::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_i32, __p: *mut i32, __n: usize) {
        allocator_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SourceLocation {
    #[inline]
    pub unsafe fn construct_SourceLocation_SourceLocation_0(
        p1: allocator_SourceLocation,
        __p: *mut SourceLocation,
        __args: SourceLocation,
    ) {
        __construct_at_SourceLocation_0b22(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SourceLocation_e927(
        p1: allocator_SourceLocation,
        __p: *mut SourceLocation,
        __args: SourceLocation,
    ) {
        __construct_at_SourceLocation_76e4(__p, __args);
    }
}

impl allocator_traits_allocator_Payload {
    #[inline]
    pub unsafe fn construct_Payload_Payload_0(p1: allocator_Payload, __p: *mut Payload, __args: *mut Payload) {
        __construct_at_Payload_Payload_Payload_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Payload_Payload_ref_0(p1: allocator_Payload, __p: *mut Payload, __args: *const Payload) {
        __construct_at_Payload_Payload_ref_Payload_ptr(__p, __args);
    }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn construct_3ef0(p1: allocator_13de, __p: *mut pair_const_usize_usize, __args: pair_const_usize_usize) {
        __construct_at_3d76(__p, __args);
    }
}

impl allocator_traits_a3ca {
    #[inline]
    pub unsafe fn __Cr_construct_usize_usize_ref_0_allocator___hash_node_usize_void_ptr_ref_usize__0fa2f(
        p1: allocator___hash_node_usize_void_ptr,
        __p: *mut usize,
        __args: usize,
    ) {
        __Cr___construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_42_4aab8(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_usize_usize_ref_0_allocator___hash_node_usize_void_ptr_ref_usize__b7572(
        p1: allocator___hash_node_usize_void_ptr,
        __p: *mut usize,
        __args: usize,
    ) {
        __Cr___construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_42_24cd8(__p, __args);
    }
}

impl allocator_traits_8784 {
    #[inline]
    pub unsafe fn construct_2862(
        p1: allocator_9f89,
        __p: *mut pair_const_string_4bbf,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_6d09(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_424e {
    #[inline]
    pub unsafe fn construct_Region_ptr_Region_ptr_ref_0(
        p1: allocator___tree_node_Region_ptr_void_ptr,
        __p: *mut *mut RegionAllocator_Region,
        __args: *mut RegionAllocator_Region,
    ) {
        __construct_at_Region_ptr_5c28(__p, __args);
    }
}

impl allocator_traits_allocator_usize {
    #[inline]
    pub unsafe fn __Cr_construct_usize_usize_ref_0_allocator_usize_ref_usize_ptr_usize_ref_361_d73a9(
        p1: allocator_usize,
        __p: *mut usize,
        __args: usize,
    ) {
        __Cr___construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_42_4aab8(__p, __args);
    }
}

impl allocator_traits_allocator_MemoryRegion {
    #[inline]
    pub unsafe fn construct_MemoryRegion_MemoryRegion_0(
        p1: allocator_MemoryRegion,
        __p: *mut MemoryRegion,
        __args: *mut MemoryRegion,
    ) {
        __construct_at_MemoryRegion_ab19(__p, __args);
    }
}

impl allocator_traits_allocator_SharedLibraryAddress {
    #[inline]
    pub unsafe fn construct_fe17(
        p1: allocator_SharedLibraryAddress,
        __p: *mut OS_SharedLibraryAddress,
        __args: *const [i8; 128],
        __args_4: *mut usize,
        __args_5: *const usize,
    ) {
        __construct_at_37c0(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_1d10(
        p1: allocator_SharedLibraryAddress,
        __p: *mut OS_SharedLibraryAddress,
        __args: *mut OS_SharedLibraryAddress,
    ) {
        __construct_at_4817(__p, __args);
    }
}

impl allocator_traits_allocator_Payload {
    #[inline]
    pub unsafe fn destroy_Payload_0(p1: allocator_Payload, __p: *mut Payload) { __destroy_at_Payload(__p); }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn __Cr_destroy_pair_const_string_string_0_allocator_0e5e_ref_pair_const_string_string_ptr_e765c(
        p1: allocator_0e5e,
        __p: *mut pair_const_string_string,
    ) {
        __destroy_at_pair_const_string_string(__p);
    }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn __Cr_destroy_string_0_allocator___hash_node_string_void_ptr_ref_strin_24e49(
        p1: allocator___hash_node_string_void_ptr,
        __p: *mut string,
    ) {
        __destroy_at_string(__p);
    }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn __Cr_destroy_pair_const_string_string_0_allocator_3c13_ref_pair_const_string_string_ptr_a5786(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
    ) {
        __destroy_at_pair_const_string_string(__p);
    }
}

impl allocator_traits_8784 {
    #[inline]
    pub unsafe fn destroy_84e4(p1: allocator_9f89, __p: *mut pair_const_string_4bbf) { __destroy_at_d9c8(__p); }
}

impl allocator_traits_a5a6 {
    #[inline]
    pub unsafe fn __Cr_destroy_pair_const_string_usize_0_allocator_28b7_ref_pair_const_string_usize_ptr__4b041(
        p1: allocator_28b7,
        __p: *mut pair_const_string_usize,
    ) {
        __destroy_at_pair_const_string_usize(__p);
    }
}

impl allocator_traits_5304 {
    #[inline]
    pub unsafe fn __Cr_destroy_string_0_allocator___tree_node_string_void_ptr_ref_strin_95e2f(
        p1: allocator___tree_node_string_void_ptr,
        __p: *mut string,
    ) {
        __destroy_at_string(__p);
    }
}

impl allocator_traits_allocator_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_destroy_pair_string_string_0_allocator_pair_string_string_ref_pair_string_st_360b4(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
    ) {
        __destroy_at_pair_string_string(__p);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_destroy_string_0_allocator_string_ref_string_ptr_372_d37c8(
        p1: allocator_string,
        __p: *mut string,
    ) {
        __destroy_at_string(__p);
    }
}

impl allocator_traits_allocator_SharedLibraryAddress {
    #[inline]
    pub unsafe fn destroy_SharedLibraryAddress_0(
        p1: allocator_SharedLibraryAddress,
        __p: *mut OS_SharedLibraryAddress,
    ) {
        __destroy_at_SharedLibraryAddress(__p);
    }
}

impl allocator_traits_allocator_SourceLocation {
    #[inline]
    pub unsafe fn max_size_allocator_SourceLocation_0(p1: allocator_SourceLocation) -> usize {
        usize::MAX / size_of::<SourceLocation>()
    }
}

impl allocator_traits_allocator_AlignedType_8 {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedType_8_0(p1: allocator_AlignedType_8) -> usize {
        usize::MAX / size_of::<AlignedType_8>()
    }
}

impl allocator_traits_allocator_Payload {
    #[inline]
    pub unsafe fn max_size_allocator_Payload_0(p1: allocator_Payload) -> usize { usize::MAX / size_of::<Payload>() }
}

impl allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_i8_0_allocator_i8_ref_385_660fe(p1: allocator_i8) -> usize {
        usize::MAX / size_of::<i8>()
    }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn max_size_e91a(p1: allocator_13de) -> usize { usize::MAX / size_of::<__hash_node_9506>() }
}

impl allocator_traits_a3ca {
    #[inline]
    pub unsafe fn max_size_a78e(p1: allocator___hash_node_usize_void_ptr) -> usize {
        usize::MAX / size_of::<__hash_node_usize_void_ptr>()
    }
}

impl allocator_traits_a8ed {
    #[inline]
    pub unsafe fn max_size_2302(p1: allocator_a829) -> usize { usize::MAX / size_of::<*mut __hash_node_base_9383>() }
}

impl allocator_traits_c77b {
    #[inline]
    pub unsafe fn max_size_b07a(p1: allocator_689d) -> usize {
        usize::MAX / size_of::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>()
    }
}

impl allocator_traits_8784 {
    #[inline]
    pub unsafe fn max_size_a58c(p1: allocator_9f89) -> usize { usize::MAX / size_of::<__tree_node_6122>() }
}

impl allocator_traits_424e {
    #[inline]
    pub unsafe fn max_size_83e9(p1: allocator___tree_node_Region_ptr_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_Region_ptr_void_ptr>()
    }
}

impl allocator_traits_allocator_usize {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_usize_0_allocator_usize_ref_385_74101(p1: allocator_usize) -> usize {
        usize::MAX / size_of::<usize>()
    }
}

impl allocator_traits_allocator_MemoryRegion {
    #[inline]
    pub unsafe fn max_size_allocator_MemoryRegion_0(p1: allocator_MemoryRegion) -> usize {
        usize::MAX / size_of::<MemoryRegion>()
    }
}

impl allocator_traits_allocator_SharedLibraryAddress {
    #[inline]
    pub unsafe fn max_size_allocator_SharedLibraryAddress_0(p1: allocator_SharedLibraryAddress) -> usize {
        usize::MAX / size_of::<OS_SharedLibraryAddress>()
    }
}

impl allocator_traits_allocator_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_i32_0(p1: allocator_i32) -> usize { usize::MAX / size_of::<i32>() }
}

impl allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_select_on_container_copy_construction_allocator_i8_0_allocator_i8_ref_396_6293e(
        __a: allocator_i8,
    ) -> allocator_i8 {
        __a
    }
}
