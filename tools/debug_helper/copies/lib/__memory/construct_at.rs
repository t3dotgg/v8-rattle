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

use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[inline]
pub unsafe fn __construct_at_TypedObject_38f9(
    __location: *mut TypedObject,
    __args: *mut TypedObject,
) -> *mut TypedObject {
    __Cr_construct_at_T_T_35_d9053::<TypedObject>(__location, TypedObject::new(__args))
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ObjectProperty(__loc: *mut unique_ptr_ObjectProperty) {
    unique_ptr_ObjectProperty::__Cr_dtor_6b4ec(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_StructProperty(__loc: *mut unique_ptr_StructProperty) {
    unique_ptr_StructProperty::__Cr_dtor_bc153(__loc);
}

#[inline]
pub unsafe fn __destroy_at_TypedObject(__loc: *mut TypedObject) { TypedObject::dtor(__loc); }
