// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[inline]
pub unsafe fn __to_address_unique_ptr_ObjectProperty(
    __p: *mut unique_ptr_ObjectProperty,
) -> *mut unique_ptr_ObjectProperty {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_StructProperty(
    __p: *mut unique_ptr_StructProperty,
) -> *mut unique_ptr_StructProperty {
    __p
}

#[inline]
pub unsafe fn __to_address_ObjectProperty_ptr(__p: *mut *mut ObjectProperty) -> *mut *mut ObjectProperty { __p }

#[inline]
pub unsafe fn __to_address_StructProperty_ptr(__p: *mut *mut StructProperty) -> *mut *mut StructProperty { __p }

#[inline]
pub unsafe fn __to_address_InstanceType(__p: *mut InstanceType) -> *mut InstanceType { __p }

#[inline]
pub unsafe fn __to_address_TypedObject(__p: *mut TypedObject) -> *mut TypedObject { __p }
