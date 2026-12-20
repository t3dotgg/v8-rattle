//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[inline(always)]
pub unsafe fn __exchange_a664(
    __obj: *mut *mut unique_ptr_ObjectProperty,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_ObjectProperty {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_ObjectProperty>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ef1d(
    __obj: *mut *mut unique_ptr_StructProperty,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_StructProperty {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_StructProperty>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_TypedObject_ptr_mutrtcvoid(
    __obj: *mut *mut TypedObject,
    __new_value: *mut *mut rt::c_void,
) -> *mut TypedObject {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<TypedObject>();
    old_value
}
