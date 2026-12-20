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
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::allocator_traits::{
    allocator_traits_1329, allocator_traits_7979, allocator_traits_allocator_InstanceType,
    allocator_traits_allocator_ObjectProperty_ptr, allocator_traits_allocator_StructProperty_ptr,
    allocator_traits_allocator_TypedObject,
};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::copies::lib::__new::allocate::{
    __libcpp_allocate_InstanceType, __libcpp_allocate_ObjectProperty_ptr, __libcpp_allocate_StructProperty_ptr,
    __libcpp_allocate_TypedObject, __libcpp_allocate_unique_ptr_ObjectProperty,
    __libcpp_allocate_unique_ptr_StructProperty, __libcpp_deallocate_InstanceType,
    __libcpp_deallocate_ObjectProperty_ptr, __libcpp_deallocate_StructProperty_ptr, __libcpp_deallocate_TypedObject,
    __libcpp_deallocate_unique_ptr_ObjectProperty, __libcpp_deallocate_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_ObjectProperty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_StructProperty {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ObjectProperty_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StructProperty_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_InstanceType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypedObject {
    pub _empty: u8,
}

impl allocator_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_ObjectProperty {
        if __n > allocator_traits_1329::max_size_5100(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_ObjectProperty(__n, align_of::<unique_ptr_ObjectProperty>())
    }
}

impl allocator_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_StructProperty {
        if __n > allocator_traits_7979::max_size_8914(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_unique_ptr_StructProperty(__n, align_of::<unique_ptr_StructProperty>())
    }
}

impl allocator_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut ObjectProperty {
        if __n > allocator_traits_allocator_ObjectProperty_ptr::max_size_allocator_ObjectProperty_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_ObjectProperty_ptr(__n, align_of::<*mut ObjectProperty>())
    }
}

impl allocator_StructProperty_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut StructProperty {
        if __n > allocator_traits_allocator_StructProperty_ptr::max_size_allocator_StructProperty_ptr_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_StructProperty_ptr(__n, align_of::<*mut StructProperty>())
    }
}

impl allocator_InstanceType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut InstanceType {
        if __n > allocator_traits_allocator_InstanceType::max_size_allocator_InstanceType_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_InstanceType(__n, align_of::<InstanceType>())
    }
}

impl allocator_TypedObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TypedObject {
        if __n > allocator_traits_allocator_TypedObject::max_size_allocator_TypedObject_0(*this) {
            __throw_bad_array_new_length();
        }
        __libcpp_allocate_TypedObject(__n, align_of::<TypedObject>())
    }
}

impl allocator_unique_ptr_ObjectProperty {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_ObjectProperty, __n: usize) {
        __libcpp_deallocate_unique_ptr_ObjectProperty(__p, __n, align_of::<unique_ptr_ObjectProperty>());
    }
}

impl allocator_unique_ptr_StructProperty {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_StructProperty, __n: usize) {
        __libcpp_deallocate_unique_ptr_StructProperty(__p, __n, align_of::<unique_ptr_StructProperty>());
    }
}

impl allocator_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut ObjectProperty, __n: usize) {
        __libcpp_deallocate_ObjectProperty_ptr(__p, __n, align_of::<*mut ObjectProperty>());
    }
}

impl allocator_StructProperty_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut StructProperty, __n: usize) {
        __libcpp_deallocate_StructProperty_ptr(__p, __n, align_of::<*mut StructProperty>());
    }
}

impl allocator_InstanceType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut InstanceType, __n: usize) {
        __libcpp_deallocate_InstanceType(__p, __n, align_of::<InstanceType>());
    }
}

impl allocator_TypedObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TypedObject, __n: usize) {
        __libcpp_deallocate_TypedObject(__p, __n, align_of::<TypedObject>());
    }
}
