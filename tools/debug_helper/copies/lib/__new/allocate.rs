//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__new/allocate.h

use crate::lib::__new::allocate::__Cr___is_overaligned_for_new_usize_e19b5;
use crate::lib::__utility::element_count::__element_count;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_ObjectProperty(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_ObjectProperty {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ObjectProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_ObjectProperty;
    }
    rt::operator_new(size) as *mut unique_ptr_ObjectProperty
}

#[inline]
pub unsafe fn __libcpp_allocate_unique_ptr_StructProperty(
    __n: __element_count,
    __align: usize,
) -> *mut unique_ptr_StructProperty {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_StructProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut unique_ptr_StructProperty;
    }
    rt::operator_new(size) as *mut unique_ptr_StructProperty
}

#[inline]
pub unsafe fn __libcpp_allocate_ObjectProperty_ptr(__n: __element_count, __align: usize) -> *mut *mut ObjectProperty {
    let size: usize = __n.wrapping_mul(size_of::<*mut ObjectProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut ObjectProperty;
    }
    rt::operator_new(size) as *mut *mut ObjectProperty
}

#[inline]
pub unsafe fn __libcpp_allocate_StructProperty_ptr(__n: __element_count, __align: usize) -> *mut *mut StructProperty {
    let size: usize = __n.wrapping_mul(size_of::<*mut StructProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut *mut StructProperty;
    }
    rt::operator_new(size) as *mut *mut StructProperty
}

#[inline]
pub unsafe fn __libcpp_allocate_InstanceType(__n: __element_count, __align: usize) -> *mut InstanceType {
    let size: usize = __n.wrapping_mul(size_of::<InstanceType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut InstanceType;
    }
    rt::operator_new(size) as *mut InstanceType
}

#[inline]
pub unsafe fn __libcpp_allocate_TypedObject(__n: __element_count, __align: usize) -> *mut TypedObject {
    let size: usize = __n.wrapping_mul(size_of::<TypedObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        return rt::operator_new_aligned(size, __align) as *mut TypedObject;
    }
    rt::operator_new(size) as *mut TypedObject
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_ObjectProperty(
    __ptr: *mut unique_ptr_ObjectProperty,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_ObjectProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_unique_ptr_StructProperty(
    __ptr: *mut unique_ptr_StructProperty,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<unique_ptr_StructProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_ObjectProperty_ptr(
    __ptr: *mut *mut ObjectProperty,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut ObjectProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_StructProperty_ptr(
    __ptr: *mut *mut StructProperty,
    __n: __element_count,
    __align: usize,
) {
    let size: usize = __n.wrapping_mul(size_of::<*mut StructProperty>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_InstanceType(__ptr: *mut InstanceType, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<InstanceType>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}

#[inline]
pub unsafe fn __libcpp_deallocate_TypedObject(__ptr: *mut TypedObject, __n: __element_count, __align: usize) {
    let size: usize = __n.wrapping_mul(size_of::<TypedObject>());
    if __Cr___is_overaligned_for_new_usize_e19b5(__align) {
        rt::operator_delete_aligned(__ptr as *mut rt::c_void);
        return;
    }
    rt::operator_delete(__ptr as *mut rt::c_void);
}
