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
use crate::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::copies::lib::__memory::construct_at::{
    __construct_at_TypedObject_38f9, __destroy_at_TypedObject, __destroy_at_unique_ptr_ObjectProperty,
    __destroy_at_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::get_object_properties::TypedObject;

impl allocator_traits<allocator<TypedObject>> {
    #[inline]
    pub unsafe fn construct_TypedObject_TypedObject_0(
        p1: allocator<TypedObject>,
        __p: *mut TypedObject,
        __args: *mut TypedObject,
    ) {
        __construct_at_TypedObject_38f9(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_TypedObject_0(p1: allocator<TypedObject>, __p: *mut TypedObject) {
        __destroy_at_TypedObject(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ObjectProperty>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_ObjectProperty_0(
        p1: allocator<unique_ptr_ObjectProperty>,
        __p: *mut unique_ptr_ObjectProperty,
    ) {
        __destroy_at_unique_ptr_ObjectProperty(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_StructProperty>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_StructProperty_0(
        p1: allocator<unique_ptr_StructProperty>,
        __p: *mut unique_ptr_StructProperty,
    ) {
        __destroy_at_unique_ptr_StructProperty(__p);
    }
}
