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

use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[inline]
pub unsafe fn construct_at_5aee(
    __location: *mut unique_ptr_ObjectProperty,
    __args: *mut unique_ptr_ObjectProperty,
) -> *mut unique_ptr_ObjectProperty {
    rt::new_at(__location, unique_ptr_ObjectProperty::new(__args))
}

#[inline]
pub unsafe fn construct_at_fe73(
    __location: *mut unique_ptr_StructProperty,
    __args: *mut unique_ptr_StructProperty,
) -> *mut unique_ptr_StructProperty {
    rt::new_at(__location, unique_ptr_StructProperty::new(__args))
}

#[inline]
pub unsafe fn construct_at_ec92(
    __location: *mut *mut ObjectProperty,
    __args: *mut ObjectProperty,
) -> *mut *mut ObjectProperty {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_7ab5(
    __location: *mut *mut StructProperty,
    __args: *mut StructProperty,
) -> *mut *mut StructProperty {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_InstanceType_d4bb(__location: *mut InstanceType, __args: InstanceType) -> *mut InstanceType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TypedObject_7e41(
    __location: *mut TypedObject,
    __args: *mut TypedObject,
) -> *mut TypedObject {
    rt::new_at(__location, TypedObject::new(__args))
}

#[inline]
pub unsafe fn __construct_at_7c62(
    __location: *mut unique_ptr_ObjectProperty,
    __args: *mut unique_ptr_ObjectProperty,
) -> *mut unique_ptr_ObjectProperty {
    construct_at_5aee(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1f4b(
    __location: *mut unique_ptr_StructProperty,
    __args: *mut unique_ptr_StructProperty,
) -> *mut unique_ptr_StructProperty {
    construct_at_fe73(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7667(
    __location: *mut *mut ObjectProperty,
    __args: *mut ObjectProperty,
) -> *mut *mut ObjectProperty {
    construct_at_ec92(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ef83(
    __location: *mut *mut StructProperty,
    __args: *mut StructProperty,
) -> *mut *mut StructProperty {
    construct_at_7ab5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_InstanceType_194d(
    __location: *mut InstanceType,
    __args: InstanceType,
) -> *mut InstanceType {
    construct_at_InstanceType_d4bb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TypedObject_38f9(
    __location: *mut TypedObject,
    __args: *mut TypedObject,
) -> *mut TypedObject {
    construct_at_TypedObject_7e41(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ObjectProperty(__loc: *mut unique_ptr_ObjectProperty) {
    unique_ptr_ObjectProperty::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_StructProperty(__loc: *mut unique_ptr_StructProperty) {
    unique_ptr_StructProperty::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_TypedObject(__loc: *mut TypedObject) { TypedObject::dtor(__loc); }
