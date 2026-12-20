// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_ObjectProperty_ptr {
    pub __i_: *mut unique_ptr_ObjectProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_StructProperty_ptr {
    pub __i_: *mut unique_ptr_StructProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ObjectProperty_ptr_ptr {
    pub __i_: *mut *mut ObjectProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StructProperty_ptr_ptr {
    pub __i_: *mut *mut StructProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_InstanceType_ptr {
    pub __i_: *mut InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypedObject_ptr {
    pub __i_: *mut TypedObject,
}

impl __wrap_iter_unique_ptr_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_ObjectProperty { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_StructProperty_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_StructProperty { self.__i_.offset(__n) }
}

impl __wrap_iter_ObjectProperty_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut ObjectProperty { self.__i_.offset(__n) }
}

impl __wrap_iter_StructProperty_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut StructProperty { self.__i_.offset(__n) }
}

impl __wrap_iter_InstanceType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut InstanceType { self.__i_.offset(__n) }
}

impl __wrap_iter_TypedObject_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TypedObject { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_ObjectProperty_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_ObjectProperty) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_StructProperty_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_StructProperty) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ObjectProperty_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut ObjectProperty) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StructProperty_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut StructProperty) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_InstanceType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut InstanceType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypedObject_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TypedObject) -> Self { Self { __i_: __x } }
}
