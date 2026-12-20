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

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_9506, __hash_node_string_void_ptr, __hash_node_usize_void_ptr,
};
use crate::lib::__memory::allocator::{
    allocator_13de, allocator_9f89, allocator___hash_node_usize_void_ptr, allocator___tree_node_Region_ptr_void_ptr,
    allocator_i8,
};
use crate::lib::__tree::{__tree_node_6122, __tree_node_Region_ptr_void_ptr};
use crate::lib::__utility::pair::{
    pair_const_string_4bbf, pair_const_string_string, pair_const_string_usize, pair_const_usize_usize,
    pair_string_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::base::platform::platform::{OS_MemoryRange, OS_SharedLibraryAddress};
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::region_allocator::RegionAllocator_Region;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
use crate::third_party::abseil_cpp::absl::status::status_builder::Stream;

#[inline]
pub unsafe fn construct_at_SourceLocation_b8e8(
    __location: *mut SourceLocation,
    __args: SourceLocation,
) -> *mut SourceLocation {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SourceLocation_055c(
    __location: *mut SourceLocation,
    __args: SourceLocation,
) -> *mut SourceLocation {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Payload_Payload_Payload_ptr(__location: *mut Payload, __args: *mut Payload) -> *mut Payload {
    Payload::status_internal_ctor_Payload_ref_34e7c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Payload_Payload_ref_Payload_ptr(
    __location: *mut Payload,
    __args: *const Payload,
) -> *mut Payload {
    Payload::status_internal_ctor_Payload_ref_12126(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Stream_string_ref_Stream_ptr(__location: *mut Stream, __args: *mut string) -> *mut Stream {
    Stream::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_62a4(
    __location: *mut __hash_node_9506,
    __args: usize,
    __args_3: allocator_13de,
    __args_4: pair_const_usize_usize,
) -> *mut __hash_node_9506 {
    __hash_node_9506::ctor_06ed(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b8c2(
    __location: *mut __hash_node_usize_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_usize_void_ptr,
    __args_4: usize,
) -> *mut __hash_node_usize_void_ptr {
    __hash_node_usize_void_ptr::ctor_99c1(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_d400(
    __location: *mut __hash_node_usize_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_usize_void_ptr,
    __args_4: usize,
) -> *mut __hash_node_usize_void_ptr {
    __hash_node_usize_void_ptr::ctor_ed50(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_23d8(
    __location: *mut __tree_node_6122,
    __args: allocator_9f89,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_6122 {
    __tree_node_6122::ctor_ec05(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_a824(
    __location: *mut __tree_node_Region_ptr_void_ptr,
    __args: allocator___tree_node_Region_ptr_void_ptr,
    __args_3: *mut RegionAllocator_Region,
) -> *mut __tree_node_Region_ptr_void_ptr {
    __tree_node_Region_ptr_void_ptr::ctor_867e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_ce1a(
    __location: *mut pair_const_string_4bbf,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_4bbf {
    pair_const_string_4bbf::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b6ae(
    __location: *mut pair_const_usize_usize,
    __args: pair_const_usize_usize,
) -> *mut pair_const_usize_usize {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_string_string_string_ptr(__location: *mut string, __args: *mut string) -> *mut string {
    string::__Cr_ctor_string_ref_c350e(__location, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_35_72fc5(
    __location: *mut usize,
    __args: usize,
) -> *mut usize {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_35_3c45e(
    __location: *mut usize,
    __args: usize,
) -> *mut usize {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_MemoryRegion_681d(
    __location: *mut MemoryRegion,
    __args: *mut MemoryRegion,
) -> *mut MemoryRegion {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_MemoryRange_570e(
    __location: *mut OS_MemoryRange,
    __args: OS_MemoryRange,
) -> *mut OS_MemoryRange {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_f871(
    __location: *mut OS_SharedLibraryAddress,
    __args: *const [i8; 128],
    __args_3: *mut usize,
    __args_4: *const usize,
) -> *mut OS_SharedLibraryAddress {
    rt::temp!(t_2, string);
    string::ctor_0(t_2.p(), __args as *const i8, rt::zeroed!(allocator_i8));
    OS_SharedLibraryAddress::ctor_string_ref(__location, t_2.live(), *__args_3, *__args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_65c9(
    __location: *mut OS_SharedLibraryAddress,
    __args: *mut OS_SharedLibraryAddress,
) -> *mut OS_SharedLibraryAddress {
    OS_SharedLibraryAddress::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Region_ptr_b366(
    __location: *mut *mut RegionAllocator_Region,
    __args: *mut RegionAllocator_Region,
) -> *mut *mut RegionAllocator_Region {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceLocation_0b22(
    __location: *mut SourceLocation,
    __args: SourceLocation,
) -> *mut SourceLocation {
    construct_at_SourceLocation_b8e8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceLocation_76e4(
    __location: *mut SourceLocation,
    __args: SourceLocation,
) -> *mut SourceLocation {
    construct_at_SourceLocation_055c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Payload_Payload_Payload_ptr(
    __location: *mut Payload,
    __args: *mut Payload,
) -> *mut Payload {
    construct_at_Payload_Payload_Payload_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Payload_Payload_ref_Payload_ptr(
    __location: *mut Payload,
    __args: *const Payload,
) -> *mut Payload {
    construct_at_Payload_Payload_ref_Payload_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Stream_string_ref_Stream_ptr(__location: *mut Stream, __args: *mut string) -> *mut Stream {
    construct_at_Stream_string_ref_Stream_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0ffb(
    __location: *mut __hash_node_9506,
    __args: usize,
    __args_3: allocator_13de,
    __args_4: pair_const_usize_usize,
) -> *mut __hash_node_9506 {
    construct_at_62a4(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ccc1(
    __location: *mut __hash_node_usize_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_usize_void_ptr,
    __args_4: usize,
) -> *mut __hash_node_usize_void_ptr {
    construct_at_b8c2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b7e9(
    __location: *mut __hash_node_usize_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_usize_void_ptr,
    __args_4: usize,
) -> *mut __hash_node_usize_void_ptr {
    construct_at_d400(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_69d4(
    __location: *mut __tree_node_6122,
    __args: allocator_9f89,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_6122 {
    construct_at_23d8(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_1891(
    __location: *mut __tree_node_Region_ptr_void_ptr,
    __args: allocator___tree_node_Region_ptr_void_ptr,
    __args_3: *mut RegionAllocator_Region,
) -> *mut __tree_node_Region_ptr_void_ptr {
    construct_at_a824(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6d09(
    __location: *mut pair_const_string_4bbf,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_4bbf {
    construct_at_ce1a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3d76(
    __location: *mut pair_const_usize_usize,
    __args: pair_const_usize_usize,
) -> *mut pair_const_usize_usize {
    construct_at_b6ae(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_string_string_ptr(__location: *mut string, __args: *mut string) -> *mut string {
    construct_at_string_string_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_42_4aab8(
    __location: *mut usize,
    __args: usize,
) -> *mut usize {
    __Cr_construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_35_72fc5(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_42_24cd8(
    __location: *mut usize,
    __args: usize,
) -> *mut usize {
    __Cr_construct_at_usize_usize_ref_usize_ptr_usize_ptr_usize_ref_35_3c45e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MemoryRegion_ab19(
    __location: *mut MemoryRegion,
    __args: *mut MemoryRegion,
) -> *mut MemoryRegion {
    construct_at_MemoryRegion_681d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MemoryRange_8fd0(
    __location: *mut OS_MemoryRange,
    __args: OS_MemoryRange,
) -> *mut OS_MemoryRange {
    construct_at_MemoryRange_570e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_37c0(
    __location: *mut OS_SharedLibraryAddress,
    __args: *const [i8; 128],
    __args_3: *mut usize,
    __args_4: *const usize,
) -> *mut OS_SharedLibraryAddress {
    construct_at_f871(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4817(
    __location: *mut OS_SharedLibraryAddress,
    __args: *mut OS_SharedLibraryAddress,
) -> *mut OS_SharedLibraryAddress {
    construct_at_65c9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Region_ptr_5c28(
    __location: *mut *mut RegionAllocator_Region,
    __args: *mut RegionAllocator_Region,
) -> *mut *mut RegionAllocator_Region {
    construct_at_Region_ptr_b366(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_Payload(__loc: *mut Payload) { Payload::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_5fbd(__loc: *mut __hash_node_459f) { __hash_node_459f::__Cr_dtor_8a3fc(__loc); }

#[inline]
pub unsafe fn __destroy_at___hash_node_string_void_ptr(__loc: *mut __hash_node_string_void_ptr) {
    __hash_node_string_void_ptr::__Cr_dtor_e17bc(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_string(__loc: *mut pair_const_string_string) {
    pair_const_string_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d9c8(__loc: *mut pair_const_string_4bbf) { pair_const_string_4bbf::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_usize(__loc: *mut pair_const_string_usize) {
    pair_const_string_usize::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_string_string(__loc: *mut pair_string_string) { pair_string_string::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_string(__loc: *mut string) { string::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SharedLibraryAddress(__loc: *mut OS_SharedLibraryAddress) {
    OS_SharedLibraryAddress::dtor(__loc);
}
