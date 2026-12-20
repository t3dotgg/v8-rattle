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

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_9506, __hash_node_base_9383, __hash_node_base___hash_node_string_void_ptr_ptr,
    __hash_node_base___hash_node_usize_void_ptr_ptr, __hash_node_base_db03, __hash_node_string_void_ptr,
    __hash_node_usize_void_ptr,
};
use crate::lib::__memory::allocator_traits::{
    allocation_result_i32_ptr, allocation_result_i8_ptr, allocator_traits_424e, allocator_traits_70da,
    allocator_traits_8784, allocator_traits_a3ca, allocator_traits_a8ed, allocator_traits_allocator_AlignedType_8,
    allocator_traits_allocator_MemoryRegion, allocator_traits_allocator_Payload,
    allocator_traits_allocator_SharedLibraryAddress, allocator_traits_allocator_SourceLocation,
    allocator_traits_allocator_i32, allocator_traits_allocator_i8, allocator_traits_allocator_usize,
    allocator_traits_c77b,
};
use crate::lib::__new::allocate::{
    __libcpp_allocate_19b4, __libcpp_allocate_7821, __libcpp_allocate_AlignedType_8, __libcpp_allocate_MemoryRegion,
    __libcpp_allocate_Payload, __libcpp_allocate_SharedLibraryAddress, __libcpp_allocate_SourceLocation,
    __libcpp_allocate___hash_node_usize_void_ptr, __libcpp_allocate___tree_node_Region_ptr_void_ptr,
    __libcpp_allocate_a25c, __libcpp_allocate_b243, __libcpp_allocate_i32, __libcpp_allocate_i8,
    __libcpp_allocate_usize, __libcpp_deallocate_0f42, __libcpp_deallocate_16f6, __libcpp_deallocate_2a7f,
    __libcpp_deallocate_3c09, __libcpp_deallocate_4ad1, __libcpp_deallocate_5b3c, __libcpp_deallocate_6554,
    __libcpp_deallocate_AlignedType_8, __libcpp_deallocate_MemoryRegion, __libcpp_deallocate_Payload,
    __libcpp_deallocate_SharedLibraryAddress, __libcpp_deallocate_SourceLocation,
    __libcpp_deallocate___hash_node_string_void_ptr, __libcpp_deallocate___hash_node_usize_void_ptr,
    __libcpp_deallocate___tree_node_Region_ptr_void_ptr, __libcpp_deallocate___tree_node_string_void_ptr,
    __libcpp_deallocate_a18e, __libcpp_deallocate_a8ca, __libcpp_deallocate_abb0, __libcpp_deallocate_f8b0,
    __libcpp_deallocate_i32, __libcpp_deallocate_i8, __libcpp_deallocate_pair_string_string,
    __libcpp_deallocate_string, __libcpp_deallocate_string_ptr, __libcpp_deallocate_usize,
};
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::lib::__tree::{
    __tree_node_2ade, __tree_node_6122, __tree_node_7f6d, __tree_node_Region_ptr_void_ptr, __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType_8;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourceLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_AlignedType_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Payload {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_0e5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9476 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_13de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_string_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_usize_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2c4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_adf1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a829 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3095 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_689d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3c13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9f89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_28b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_string_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_Region_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MemoryRegion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SharedLibraryAddress {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_i32 {
    pub _empty: u8,
}

impl allocator_AlignedType_8 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_SourceLocation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourceLocation {
        if __n > allocator_traits_allocator_SourceLocation::max_size_allocator_SourceLocation_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SourceLocation(__n, align_of::<SourceLocation>())
    }
}

impl allocator_AlignedType_8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut AlignedType_8 {
        if __n > allocator_traits_allocator_AlignedType_8::max_size_allocator_AlignedType_8_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_AlignedType_8(__n, align_of::<AlignedType_8>())
    }
}

impl allocator_Payload {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Payload {
        if __n > allocator_traits_allocator_Payload::max_size_allocator_Payload_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_Payload(__n, align_of::<Payload>())
    }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_f8517(this: *mut Self, __n: usize) -> *mut i8 {
        if __n > allocator_traits_allocator_i8::__Cr_max_size_allocator_i8_0_allocator_i8_ref_385_660fe(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_i8(__n, align_of::<i8>())
    }
}

impl allocator_13de {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_6b1ae(this: *mut Self, __n: usize) -> *mut __hash_node_9506 {
        if __n > allocator_traits_70da::max_size_e91a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_19b4(__n, align_of::<__hash_node_9506>())
    }
}

impl allocator___hash_node_usize_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_usize_void_ptr {
        if __n > allocator_traits_a3ca::max_size_a78e(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___hash_node_usize_void_ptr(__n, align_of::<__hash_node_usize_void_ptr>())
    }
}

impl allocator_a829 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_02e19(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9383 {
        if __n > allocator_traits_a8ed::max_size_2302(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_b243(__n, align_of::<*mut __hash_node_base_9383>())
    }
}

impl allocator_689d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr {
        if __n > allocator_traits_c77b::max_size_b07a(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_7821(__n, align_of::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>())
    }
}

impl allocator_9f89 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_6122 {
        if __n > allocator_traits_8784::max_size_a58c(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_a25c(__n, align_of::<__tree_node_6122>())
    }
}

impl allocator___tree_node_Region_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_Region_ptr_void_ptr {
        if __n > allocator_traits_424e::max_size_83e9(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate___tree_node_Region_ptr_void_ptr(__n, align_of::<__tree_node_Region_ptr_void_ptr>())
    }
}

impl allocator_usize {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_2e870(this: *mut Self, __n: usize) -> *mut usize {
        if __n > allocator_traits_allocator_usize::__Cr_max_size_allocator_usize_0_allocator_usize_ref_385_74101(*this)
        {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_usize(__n, align_of::<usize>())
    }
}

impl allocator_MemoryRegion {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MemoryRegion {
        if __n > allocator_traits_allocator_MemoryRegion::max_size_allocator_MemoryRegion_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_MemoryRegion(__n, align_of::<MemoryRegion>())
    }
}

impl allocator_SharedLibraryAddress {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut OS_SharedLibraryAddress {
        if __n > allocator_traits_allocator_SharedLibraryAddress::max_size_allocator_SharedLibraryAddress_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_SharedLibraryAddress(__n, align_of::<OS_SharedLibraryAddress>())
    }
}

impl allocator_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut i32 {
        if __n > allocator_traits_allocator_i32::max_size_allocator_i32_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_i32(__n, align_of::<i32>())
    }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn allocate_at_least(this: *mut Self, __n: usize) -> allocation_result_i8_ptr {
        allocation_result_i8_ptr { ptr: rt::ok!(Self::__Cr_allocate_usize_f8517(this, __n)), count: __n }
    }
}

impl allocator_i32 {
    #[inline]
    pub unsafe fn allocate_at_least(this: *mut Self, __n: usize) -> allocation_result_i32_ptr {
        allocation_result_i32_ptr { ptr: Self::allocate(this, __n), count: __n }
    }
}

impl allocator_SourceLocation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourceLocation, __n: usize) {
        __libcpp_deallocate_SourceLocation(__p, __n, align_of::<SourceLocation>());
    }
}

impl allocator_AlignedType_8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut AlignedType_8, __n: usize) {
        __libcpp_deallocate_AlignedType_8(__p, __n, align_of::<AlignedType_8>());
    }
}

impl allocator_Payload {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Payload, __n: usize) {
        __libcpp_deallocate_Payload(__p, __n, align_of::<Payload>());
    }
}

impl allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_deallocate_i8_ptr_usize_ce1ab(this: *mut Self, __p: *mut i8, __n: usize) {
        __libcpp_deallocate_i8(__p, __n, align_of::<i8>());
    }
}

impl allocator_0e5e {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_459f_ptr_usize_c0a35(
        this: *mut Self,
        __p: *mut __hash_node_459f,
        __n: usize,
    ) {
        __libcpp_deallocate_4ad1(__p, __n, align_of::<__hash_node_459f>());
    }
}

impl allocator_13de {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_9506_ptr_usize_87a88(
        this: *mut Self,
        __p: *mut __hash_node_9506,
        __n: usize,
    ) {
        __libcpp_deallocate_abb0(__p, __n, align_of::<__hash_node_9506>());
    }

    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_9506_ptr_usize_44b72(
        this: *mut Self,
        __p: *mut __hash_node_9506,
        __n: usize,
    ) {
        __libcpp_deallocate_2a7f(__p, __n, align_of::<__hash_node_9506>());
    }
}

impl allocator___hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_string_void_ptr_ptr_usize_60b1d(
        this: *mut Self,
        __p: *mut __hash_node_string_void_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate___hash_node_string_void_ptr(__p, __n, align_of::<__hash_node_string_void_ptr>());
    }
}

impl allocator___hash_node_usize_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_usize_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_usize_void_ptr(__p, __n, align_of::<__hash_node_usize_void_ptr>());
    }
}

impl allocator_2c4f {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_db03_ptr_ptr_usize_85857(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_db03,
        __n: usize,
    ) {
        __libcpp_deallocate_5b3c(__p, __n, align_of::<*mut __hash_node_base_db03>());
    }
}

impl allocator_a829 {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_9383_ptr_ptr_usize_cfb86(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_9383,
        __n: usize,
    ) {
        __libcpp_deallocate_0f42(__p, __n, align_of::<*mut __hash_node_base_9383>());
    }

    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_9383_ptr_ptr_usize_004a7(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_9383,
        __n: usize,
    ) {
        __libcpp_deallocate_16f6(__p, __n, align_of::<*mut __hash_node_base_9383>());
    }
}

impl allocator_3095 {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base___hash_node_string_void_ptr_pt_3d068(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_a8ca(__p, __n, align_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>());
    }
}

impl allocator_689d {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        __p: *mut *mut __hash_node_base___hash_node_usize_void_ptr_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate_a18e(__p, __n, align_of::<*mut __hash_node_base___hash_node_usize_void_ptr_ptr>());
    }
}

impl allocator_3c13 {
    #[inline]
    pub unsafe fn __Cr_deallocate___tree_node_7f6d_ptr_usize_7b8c2(
        this: *mut Self,
        __p: *mut __tree_node_7f6d,
        __n: usize,
    ) {
        __libcpp_deallocate_3c09(__p, __n, align_of::<__tree_node_7f6d>());
    }
}

impl allocator_9f89 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_6122, __n: usize) {
        __libcpp_deallocate_f8b0(__p, __n, align_of::<__tree_node_6122>());
    }
}

impl allocator_28b7 {
    #[inline]
    pub unsafe fn __Cr_deallocate___tree_node_2ade_ptr_usize_ce045(
        this: *mut Self,
        __p: *mut __tree_node_2ade,
        __n: usize,
    ) {
        __libcpp_deallocate_6554(__p, __n, align_of::<__tree_node_2ade>());
    }
}

impl allocator___tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate___tree_node_string_void_ptr_ptr_usize_b0c72(
        this: *mut Self,
        __p: *mut __tree_node_string_void_ptr,
        __n: usize,
    ) {
        __libcpp_deallocate___tree_node_string_void_ptr(__p, __n, align_of::<__tree_node_string_void_ptr>());
    }
}

impl allocator___tree_node_Region_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_Region_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_Region_ptr_void_ptr(__p, __n, align_of::<__tree_node_Region_ptr_void_ptr>());
    }
}

impl allocator_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_deallocate_pair_string_string_ptr_usize_5de66(
        this: *mut Self,
        __p: *mut pair_string_string,
        __n: usize,
    ) {
        __libcpp_deallocate_pair_string_string(__p, __n, align_of::<pair_string_string>());
    }
}

impl allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_deallocate_string_ptr_ptr_usize_e6357(this: *mut Self, __p: *mut *mut string, __n: usize) {
        __libcpp_deallocate_string_ptr(__p, __n, align_of::<*mut string>());
    }
}

impl allocator_string {
    #[inline]
    pub unsafe fn __Cr_deallocate_string_ptr_usize_79aa0(this: *mut Self, __p: *mut string, __n: usize) {
        __libcpp_deallocate_string(__p, __n, align_of::<string>());
    }
}

impl allocator_usize {
    #[inline]
    pub unsafe fn __Cr_deallocate_usize_ptr_usize_67645(this: *mut Self, __p: *mut usize, __n: usize) {
        __libcpp_deallocate_usize(__p, __n, align_of::<usize>());
    }
}

impl allocator_MemoryRegion {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MemoryRegion, __n: usize) {
        __libcpp_deallocate_MemoryRegion(__p, __n, align_of::<MemoryRegion>());
    }
}

impl allocator_SharedLibraryAddress {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut OS_SharedLibraryAddress, __n: usize) {
        __libcpp_deallocate_SharedLibraryAddress(__p, __n, align_of::<OS_SharedLibraryAddress>());
    }
}

impl allocator_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut i32, __n: usize) {
        __libcpp_deallocate_i32(__p, __n, align_of::<i32>());
    }
}
