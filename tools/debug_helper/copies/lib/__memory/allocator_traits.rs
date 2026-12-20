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

use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::allocator::{
    allocator_InstanceType, allocator_ObjectProperty_ptr, allocator_StructProperty_ptr, allocator_TypedObject,
    allocator_unique_ptr_ObjectProperty, allocator_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::construct_at::{
    __construct_at_1f4b, __construct_at_7667, __construct_at_7c62, __construct_at_InstanceType_194d,
    __construct_at_TypedObject_38f9, __construct_at_ef83, __destroy_at_TypedObject,
    __destroy_at_unique_ptr_ObjectProperty, __destroy_at_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1329 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7979 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ObjectProperty_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_StructProperty_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_InstanceType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TypedObject {
    pub _empty: u8,
}

impl allocator_traits_1329 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_ObjectProperty,
        __p: *mut unique_ptr_ObjectProperty,
        __n: usize,
    ) {
        allocator_unique_ptr_ObjectProperty::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7979 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_StructProperty,
        __p: *mut unique_ptr_StructProperty,
        __n: usize,
    ) {
        allocator_unique_ptr_StructProperty::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ObjectProperty_ptr, __p: *mut *mut ObjectProperty, __n: usize) {
        allocator_ObjectProperty_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_StructProperty_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_StructProperty_ptr, __p: *mut *mut StructProperty, __n: usize) {
        allocator_StructProperty_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_InstanceType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_InstanceType, __p: *mut InstanceType, __n: usize) {
        allocator_InstanceType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TypedObject {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TypedObject, __p: *mut TypedObject, __n: usize) {
        allocator_TypedObject::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1329 {
    #[inline]
    pub unsafe fn construct_89c7(
        p1: allocator_unique_ptr_ObjectProperty,
        __p: *mut unique_ptr_ObjectProperty,
        __args: *mut unique_ptr_ObjectProperty,
    ) {
        __construct_at_7c62(__p, __args);
    }
}

impl allocator_traits_7979 {
    #[inline]
    pub unsafe fn construct_6781(
        p1: allocator_unique_ptr_StructProperty,
        __p: *mut unique_ptr_StructProperty,
        __args: *mut unique_ptr_StructProperty,
    ) {
        __construct_at_1f4b(__p, __args);
    }
}

impl allocator_traits_allocator_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn construct_37a7(
        p1: allocator_ObjectProperty_ptr,
        __p: *mut *mut ObjectProperty,
        __args: *mut ObjectProperty,
    ) {
        __construct_at_7667(__p, __args);
    }
}

impl allocator_traits_allocator_StructProperty_ptr {
    #[inline]
    pub unsafe fn construct_e1dc(
        p1: allocator_StructProperty_ptr,
        __p: *mut *mut StructProperty,
        __args: *mut StructProperty,
    ) {
        __construct_at_ef83(__p, __args);
    }
}

impl allocator_traits_allocator_InstanceType {
    #[inline]
    pub unsafe fn construct_InstanceType_InstanceType_0(
        p1: allocator_InstanceType,
        __p: *mut InstanceType,
        __args: InstanceType,
    ) {
        __construct_at_InstanceType_194d(__p, __args);
    }
}

impl allocator_traits_allocator_TypedObject {
    #[inline]
    pub unsafe fn construct_TypedObject_TypedObject_0(
        p1: allocator_TypedObject,
        __p: *mut TypedObject,
        __args: *mut TypedObject,
    ) {
        __construct_at_TypedObject_38f9(__p, __args);
    }
}

impl allocator_traits_1329 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ObjectProperty_0(
        p1: allocator_unique_ptr_ObjectProperty,
        __p: *mut unique_ptr_ObjectProperty,
    ) {
        __destroy_at_unique_ptr_ObjectProperty(__p);
    }
}

impl allocator_traits_7979 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_StructProperty_0(
        p1: allocator_unique_ptr_StructProperty,
        __p: *mut unique_ptr_StructProperty,
    ) {
        __destroy_at_unique_ptr_StructProperty(__p);
    }
}

impl allocator_traits_allocator_TypedObject {
    #[inline]
    pub unsafe fn destroy_TypedObject_0(p1: allocator_TypedObject, __p: *mut TypedObject) {
        __destroy_at_TypedObject(__p);
    }
}

impl allocator_traits_1329 {
    #[inline]
    pub unsafe fn max_size_5100(p1: allocator_unique_ptr_ObjectProperty) -> usize {
        usize::MAX / size_of::<unique_ptr_ObjectProperty>()
    }
}

impl allocator_traits_7979 {
    #[inline]
    pub unsafe fn max_size_8914(p1: allocator_unique_ptr_StructProperty) -> usize {
        usize::MAX / size_of::<unique_ptr_StructProperty>()
    }
}

impl allocator_traits_allocator_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_ObjectProperty_ptr_0(p1: allocator_ObjectProperty_ptr) -> usize {
        usize::MAX / size_of::<*mut ObjectProperty>()
    }
}

impl allocator_traits_allocator_StructProperty_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_StructProperty_ptr_0(p1: allocator_StructProperty_ptr) -> usize {
        usize::MAX / size_of::<*mut StructProperty>()
    }
}

impl allocator_traits_allocator_InstanceType {
    #[inline]
    pub unsafe fn max_size_allocator_InstanceType_0(p1: allocator_InstanceType) -> usize {
        usize::MAX / size_of::<InstanceType>()
    }
}

impl allocator_traits_allocator_TypedObject {
    #[inline]
    pub unsafe fn max_size_allocator_TypedObject_0(p1: allocator_TypedObject) -> usize {
        usize::MAX / size_of::<TypedObject>()
    }
}
