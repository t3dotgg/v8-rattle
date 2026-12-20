//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::allocator::{
    allocator_InstanceType, allocator_ObjectProperty_ptr, allocator_StructProperty_ptr, allocator_TypedObject,
    allocator_unique_ptr_ObjectProperty, allocator_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_ObjectProperty_ptr {
    pub ptr: *mut unique_ptr_ObjectProperty,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_StructProperty_ptr {
    pub ptr: *mut unique_ptr_StructProperty,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ObjectProperty_ptr_ptr {
    pub ptr: *mut *mut ObjectProperty,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StructProperty_ptr_ptr {
    pub ptr: *mut *mut StructProperty,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_InstanceType_ptr {
    pub ptr: *mut InstanceType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypedObject_ptr {
    pub ptr: *mut TypedObject,
    pub count: usize,
}

impl __allocation_result_unique_ptr_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_ObjectProperty, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_StructProperty_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_StructProperty, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ObjectProperty_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut ObjectProperty, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StructProperty_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut StructProperty, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_InstanceType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut InstanceType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TypedObject_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TypedObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_f25b(
    __alloc: *mut allocator_unique_ptr_ObjectProperty,
    __n: usize,
) -> __allocation_result_unique_ptr_ObjectProperty_ptr {
    __allocation_result_unique_ptr_ObjectProperty_ptr::new(
        allocator_unique_ptr_ObjectProperty::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_02c7(
    __alloc: *mut allocator_unique_ptr_StructProperty,
    __n: usize,
) -> __allocation_result_unique_ptr_StructProperty_ptr {
    __allocation_result_unique_ptr_StructProperty_ptr::new(
        allocator_unique_ptr_StructProperty::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_f336(
    __alloc: *mut allocator_ObjectProperty_ptr,
    __n: usize,
) -> __allocation_result_ObjectProperty_ptr_ptr {
    __allocation_result_ObjectProperty_ptr_ptr::new(allocator_ObjectProperty_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_51ae(
    __alloc: *mut allocator_StructProperty_ptr,
    __n: usize,
) -> __allocation_result_StructProperty_ptr_ptr {
    __allocation_result_StructProperty_ptr_ptr::new(allocator_StructProperty_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_49c0(
    __alloc: *mut allocator_InstanceType,
    __n: usize,
) -> __allocation_result_InstanceType_ptr {
    __allocation_result_InstanceType_ptr::new(allocator_InstanceType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_607f(
    __alloc: *mut allocator_TypedObject,
    __n: usize,
) -> __allocation_result_TypedObject_ptr {
    __allocation_result_TypedObject_ptr::new(allocator_TypedObject::allocate(__alloc, __n), __n)
}
