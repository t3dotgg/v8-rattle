//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[inline]
pub unsafe fn swap_unique_ptr_ObjectProperty_ptr(
    __x: *mut *mut unique_ptr_ObjectProperty,
    __y: *mut *mut unique_ptr_ObjectProperty,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_StructProperty_ptr(
    __x: *mut *mut unique_ptr_StructProperty,
    __y: *mut *mut unique_ptr_StructProperty,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ObjectProperty_ptr_ptr(__x: *mut *mut *mut ObjectProperty, __y: *mut *mut *mut ObjectProperty) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StructProperty_ptr_ptr(__x: *mut *mut *mut StructProperty, __y: *mut *mut *mut StructProperty) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InstanceType_ptr(__x: *mut *mut InstanceType, __y: *mut *mut InstanceType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypedObject_ptr(__x: *mut *mut TypedObject, __y: *mut *mut TypedObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
