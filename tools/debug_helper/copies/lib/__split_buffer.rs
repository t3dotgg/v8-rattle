// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::lib::__type_traits::integral_constant::false_type;
use crate::lib::__utility::swap::swap_usize;
use crate::src::objects::instance_type::InstanceType;
use crate::tools::debug_helper::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_02c7, __allocate_at_least_49c0, __allocate_at_least_51ae, __allocate_at_least_607f,
    __allocate_at_least_f25b, __allocate_at_least_f336,
};
use crate::tools::debug_helper::copies::lib::__memory::allocator::{
    allocator_InstanceType, allocator_ObjectProperty_ptr, allocator_StructProperty_ptr, allocator_TypedObject,
    allocator_unique_ptr_ObjectProperty, allocator_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::allocator_traits::{
    allocator_traits_1329, allocator_traits_7979, allocator_traits_allocator_InstanceType,
    allocator_traits_allocator_ObjectProperty_ptr, allocator_traits_allocator_StructProperty_ptr,
    allocator_traits_allocator_TypedObject,
};
use crate::tools::debug_helper::copies::lib::__memory::pointer_traits::{
    __to_address_InstanceType, __to_address_ObjectProperty_ptr, __to_address_StructProperty_ptr,
    __to_address_TypedObject, __to_address_unique_ptr_ObjectProperty, __to_address_unique_ptr_StructProperty,
};
use crate::tools::debug_helper::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_23f2, __uninitialized_allocator_relocate_274f,
    __uninitialized_allocator_relocate_7d4e, __uninitialized_allocator_relocate_a96a,
    __uninitialized_allocator_relocate_c72b, __uninitialized_allocator_relocate_f5f6,
};
use crate::tools::debug_helper::copies::lib::__memory::unique_ptr::{unique_ptr_ObjectProperty, unique_ptr_StructProperty};
use crate::tools::debug_helper::copies::lib::__utility::swap::{
    swap_InstanceType_ptr, swap_ObjectProperty_ptr_ptr, swap_StructProperty_ptr_ptr, swap_TypedObject_ptr,
    swap_unique_ptr_ObjectProperty_ptr, swap_unique_ptr_StructProperty_ptr,
};
use crate::tools::debug_helper::debug_helper::{ObjectProperty, StructProperty};
use crate::tools::debug_helper::get_object_properties::TypedObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_1534 {
    pub __front_cap_: *mut unique_ptr_ObjectProperty,
    pub __begin_: *mut unique_ptr_ObjectProperty,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ecee {
    pub __front_cap_: *mut unique_ptr_StructProperty,
    pub __begin_: *mut unique_ptr_StructProperty,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d70c {
    pub __front_cap_: *mut *mut ObjectProperty,
    pub __begin_: *mut *mut ObjectProperty,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2839 {
    pub __front_cap_: *mut *mut StructProperty,
    pub __begin_: *mut *mut StructProperty,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5572 {
    pub __front_cap_: *mut InstanceType,
    pub __begin_: *mut InstanceType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_95c8 {
    pub __front_cap_: *mut TypedObject,
    pub __begin_: *mut TypedObject,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_ObjectProperty) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_ObjectProperty>(),
            __begin_: std::ptr::null_mut::<unique_ptr_ObjectProperty>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_StructProperty) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_StructProperty>(),
            __begin_: std::ptr::null_mut::<unique_ptr_StructProperty>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ObjectProperty_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut ObjectProperty>(),
            __begin_: std::ptr::null_mut::<*mut ObjectProperty>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_StructProperty_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut StructProperty>(),
            __begin_: std::ptr::null_mut::<*mut StructProperty>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_InstanceType) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<InstanceType>(),
            __begin_: std::ptr::null_mut::<InstanceType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TypedObject) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TypedObject>(),
            __begin_: std::ptr::null_mut::<TypedObject>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_ObjectProperty { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_StructProperty { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut ObjectProperty { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut StructProperty { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut InstanceType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TypedObject { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_ObjectProperty { (*this).__begin_ }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_StructProperty { (*this).__begin_ }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut ObjectProperty { (*this).__begin_ }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut StructProperty { (*this).__begin_ }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut InstanceType { (*this).__begin_ }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TypedObject { (*this).__begin_ }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_ObjectProperty { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_StructProperty { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut ObjectProperty { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut StructProperty { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut InstanceType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TypedObject { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_ObjectProperty {
        this as *mut allocator_unique_ptr_ObjectProperty
    }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_StructProperty {
        this as *mut allocator_unique_ptr_StructProperty
    }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ObjectProperty_ptr {
        this as *mut allocator_ObjectProperty_ptr
    }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_StructProperty_ptr {
        this as *mut allocator_StructProperty_ptr
    }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_InstanceType {
        this as *mut allocator_InstanceType
    }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TypedObject { this as *mut allocator_TypedObject }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_ObjectProperty) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_StructProperty) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut ObjectProperty) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut StructProperty) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut InstanceType) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TypedObject) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_ObjectProperty,
        __new_end: *mut unique_ptr_ObjectProperty,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_StructProperty,
        __new_end: *mut unique_ptr_StructProperty,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut ObjectProperty,
        __new_end: *mut *mut ObjectProperty,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut StructProperty,
        __new_end: *mut *mut StructProperty,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut InstanceType, __new_end: *mut InstanceType) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TypedObject, __new_end: *mut TypedObject) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_ObjectProperty) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_StructProperty) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut ObjectProperty) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut StructProperty) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut InstanceType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TypedObject) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_ObjectProperty,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_ObjectProperty_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_StructProperty,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_StructProperty_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut ObjectProperty,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ObjectProperty_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut StructProperty,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_StructProperty_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut InstanceType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_InstanceType_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TypedObject,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TypedObject_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_1534 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_ObjectProperty,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_ObjectProperty = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_ObjectProperty = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f5f6(
            this as *mut allocator_unique_ptr_ObjectProperty,
            __to_address_unique_ptr_ObjectProperty(*__first),
            __to_address_unique_ptr_ObjectProperty(last),
            __to_address_unique_ptr_ObjectProperty(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ecee {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_StructProperty,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_StructProperty = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_StructProperty = (*__first).add(*__n);
        __uninitialized_allocator_relocate_23f2(
            this as *mut allocator_unique_ptr_StructProperty,
            __to_address_unique_ptr_StructProperty(*__first),
            __to_address_unique_ptr_StructProperty(last),
            __to_address_unique_ptr_StructProperty(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d70c {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut ObjectProperty,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut ObjectProperty = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut ObjectProperty = (*__first).add(*__n);
        __uninitialized_allocator_relocate_274f(
            this as *mut allocator_ObjectProperty_ptr,
            __to_address_ObjectProperty_ptr(*__first),
            __to_address_ObjectProperty_ptr(last),
            __to_address_ObjectProperty_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2839 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut StructProperty,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut StructProperty = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut StructProperty = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a96a(
            this as *mut allocator_StructProperty_ptr,
            __to_address_StructProperty_ptr(*__first),
            __to_address_StructProperty_ptr(last),
            __to_address_StructProperty_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5572 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut InstanceType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut InstanceType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut InstanceType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c72b(
            this as *mut allocator_InstanceType,
            __to_address_InstanceType(*__first),
            __to_address_InstanceType(last),
            __to_address_InstanceType(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_95c8 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut TypedObject, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut TypedObject = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TypedObject = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7d4e(
            this as *mut allocator_TypedObject,
            __to_address_TypedObject(*__first),
            __to_address_TypedObject(last),
            __to_address_TypedObject(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9dcd {
    pub base: __split_buffer_size_layout_1534,
}

impl rt::Destroy for __split_buffer_9dcd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9dcd) { __split_buffer_9dcd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_574b {
    pub base: __split_buffer_size_layout_ecee,
}

impl rt::Destroy for __split_buffer_574b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_574b) { __split_buffer_574b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_4704 {
    pub base: __split_buffer_size_layout_d70c,
}

impl rt::Destroy for __split_buffer_4704 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4704) { __split_buffer_4704::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_d456 {
    pub base: __split_buffer_size_layout_2839,
}

impl rt::Destroy for __split_buffer_d456 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d456) { __split_buffer_d456::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_InstanceType_9379 {
    pub base: __split_buffer_size_layout_5572,
}

impl rt::Destroy for __split_buffer_InstanceType_9379 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_InstanceType_9379) { __split_buffer_InstanceType_9379::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TypedObject_11b7 {
    pub base: __split_buffer_size_layout_95c8,
}

impl rt::Destroy for __split_buffer_TypedObject_11b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypedObject_11b7) { __split_buffer_TypedObject_11b7::dtor(this) }
}

impl __split_buffer_9dcd {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_1534::begin(this as *mut __split_buffer_size_layout_1534),
        );
    }
}

impl __split_buffer_574b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ecee::begin(this as *mut __split_buffer_size_layout_ecee),
        );
    }
}

impl __split_buffer_4704 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d70c::begin(this as *mut __split_buffer_size_layout_d70c),
        );
    }
}

impl __split_buffer_d456 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2839::begin(this as *mut __split_buffer_size_layout_2839),
        );
    }
}

impl __split_buffer_InstanceType_9379 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5572::begin(this as *mut __split_buffer_size_layout_5572),
        );
    }
}

impl __split_buffer_TypedObject_11b7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_95c8::begin(this as *mut __split_buffer_size_layout_95c8),
        );
    }
}

impl __split_buffer_9dcd {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_ObjectProperty) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_574b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_StructProperty) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_4704 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut ObjectProperty) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_d456 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut StructProperty) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_InstanceType_9379 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut InstanceType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TypedObject_11b7 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TypedObject) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_9dcd {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ObjectProperty,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_1534::end(this as *mut __split_buffer_size_layout_1534);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_1329::destroy_unique_ptr_ObjectProperty_0(
                *__split_buffer_size_layout_1534::__get_allocator(this as *mut __split_buffer_size_layout_1534),
                __to_address_unique_ptr_ObjectProperty(end),
            );
        }
        __split_buffer_size_layout_1534::__set_sentinel(this as *mut __split_buffer_size_layout_1534, end);
    }
}

impl __split_buffer_574b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_StructProperty,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_ecee::end(this as *mut __split_buffer_size_layout_ecee);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_7979::destroy_unique_ptr_StructProperty_0(
                *__split_buffer_size_layout_ecee::__get_allocator(this as *mut __split_buffer_size_layout_ecee),
                __to_address_unique_ptr_StructProperty(end),
            );
        }
        __split_buffer_size_layout_ecee::__set_sentinel(this as *mut __split_buffer_size_layout_ecee, end);
    }
}

impl __split_buffer_4704 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut ObjectProperty, p2: false_type) {
        let mut end = __split_buffer_size_layout_d70c::end(this as *mut __split_buffer_size_layout_d70c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_d70c::__set_sentinel(this as *mut __split_buffer_size_layout_d70c, end);
    }
}

impl __split_buffer_d456 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut StructProperty, p2: false_type) {
        let mut end = __split_buffer_size_layout_2839::end(this as *mut __split_buffer_size_layout_2839);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_2839::__set_sentinel(this as *mut __split_buffer_size_layout_2839, end);
    }
}

impl __split_buffer_InstanceType_9379 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut InstanceType, p2: false_type) {
        let mut end = __split_buffer_size_layout_5572::end(this as *mut __split_buffer_size_layout_5572);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_5572::__set_sentinel(this as *mut __split_buffer_size_layout_5572, end);
    }
}

impl __split_buffer_TypedObject_11b7 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TypedObject, p2: false_type) {
        let mut end = __split_buffer_size_layout_95c8::end(this as *mut __split_buffer_size_layout_95c8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_TypedObject::destroy_TypedObject_0(
                *__split_buffer_size_layout_95c8::__get_allocator(this as *mut __split_buffer_size_layout_95c8),
                __to_address_TypedObject(end),
            );
        }
        __split_buffer_size_layout_95c8::__set_sentinel(this as *mut __split_buffer_size_layout_95c8, end);
    }
}

impl __split_buffer_9dcd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_ObjectProperty) {
        *(this as *mut __split_buffer_size_layout_1534) = __split_buffer_size_layout_1534::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f25b(
                __split_buffer_size_layout_1534::__get_allocator(this as *mut __split_buffer_size_layout_1534),
                __cap,
            );
            __split_buffer_size_layout_1534::__set_data(this as *mut __split_buffer_size_layout_1534, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_ObjectProperty =
            __split_buffer_size_layout_1534::__front_cap(this as *mut __split_buffer_size_layout_1534).add(__start);
        __split_buffer_size_layout_1534::__set_valid_range(this as *mut __split_buffer_size_layout_1534, begin, begin);
        __split_buffer_size_layout_1534::__set_capacity(this as *mut __split_buffer_size_layout_1534, __cap);
    }
}

impl __split_buffer_574b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_StructProperty) {
        *(this as *mut __split_buffer_size_layout_ecee) = __split_buffer_size_layout_ecee::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_02c7(
                __split_buffer_size_layout_ecee::__get_allocator(this as *mut __split_buffer_size_layout_ecee),
                __cap,
            );
            __split_buffer_size_layout_ecee::__set_data(this as *mut __split_buffer_size_layout_ecee, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_StructProperty =
            __split_buffer_size_layout_ecee::__front_cap(this as *mut __split_buffer_size_layout_ecee).add(__start);
        __split_buffer_size_layout_ecee::__set_valid_range(this as *mut __split_buffer_size_layout_ecee, begin, begin);
        __split_buffer_size_layout_ecee::__set_capacity(this as *mut __split_buffer_size_layout_ecee, __cap);
    }
}

impl __split_buffer_4704 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ObjectProperty_ptr) {
        *(this as *mut __split_buffer_size_layout_d70c) = __split_buffer_size_layout_d70c::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f336(
                __split_buffer_size_layout_d70c::__get_allocator(this as *mut __split_buffer_size_layout_d70c),
                __cap,
            );
            __split_buffer_size_layout_d70c::__set_data(this as *mut __split_buffer_size_layout_d70c, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut ObjectProperty =
            __split_buffer_size_layout_d70c::__front_cap(this as *mut __split_buffer_size_layout_d70c).add(__start);
        __split_buffer_size_layout_d70c::__set_valid_range(this as *mut __split_buffer_size_layout_d70c, begin, begin);
        __split_buffer_size_layout_d70c::__set_capacity(this as *mut __split_buffer_size_layout_d70c, __cap);
    }
}

impl __split_buffer_d456 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_StructProperty_ptr) {
        *(this as *mut __split_buffer_size_layout_2839) = __split_buffer_size_layout_2839::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_51ae(
                __split_buffer_size_layout_2839::__get_allocator(this as *mut __split_buffer_size_layout_2839),
                __cap,
            );
            __split_buffer_size_layout_2839::__set_data(this as *mut __split_buffer_size_layout_2839, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut StructProperty =
            __split_buffer_size_layout_2839::__front_cap(this as *mut __split_buffer_size_layout_2839).add(__start);
        __split_buffer_size_layout_2839::__set_valid_range(this as *mut __split_buffer_size_layout_2839, begin, begin);
        __split_buffer_size_layout_2839::__set_capacity(this as *mut __split_buffer_size_layout_2839, __cap);
    }
}

impl __split_buffer_InstanceType_9379 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_InstanceType) {
        *(this as *mut __split_buffer_size_layout_5572) = __split_buffer_size_layout_5572::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_49c0(
                __split_buffer_size_layout_5572::__get_allocator(this as *mut __split_buffer_size_layout_5572),
                __cap,
            );
            __split_buffer_size_layout_5572::__set_data(this as *mut __split_buffer_size_layout_5572, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut InstanceType =
            __split_buffer_size_layout_5572::__front_cap(this as *mut __split_buffer_size_layout_5572).add(__start);
        __split_buffer_size_layout_5572::__set_valid_range(this as *mut __split_buffer_size_layout_5572, begin, begin);
        __split_buffer_size_layout_5572::__set_capacity(this as *mut __split_buffer_size_layout_5572, __cap);
    }
}

impl __split_buffer_TypedObject_11b7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TypedObject) {
        *(this as *mut __split_buffer_size_layout_95c8) = __split_buffer_size_layout_95c8::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_607f(
                __split_buffer_size_layout_95c8::__get_allocator(this as *mut __split_buffer_size_layout_95c8),
                __cap,
            );
            __split_buffer_size_layout_95c8::__set_data(this as *mut __split_buffer_size_layout_95c8, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TypedObject =
            __split_buffer_size_layout_95c8::__front_cap(this as *mut __split_buffer_size_layout_95c8).add(__start);
        __split_buffer_size_layout_95c8::__set_valid_range(this as *mut __split_buffer_size_layout_95c8, begin, begin);
        __split_buffer_size_layout_95c8::__set_capacity(this as *mut __split_buffer_size_layout_95c8, __cap);
    }
}

impl __split_buffer_9dcd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_1534::__front_cap(this as *mut __split_buffer_size_layout_1534).is_null() {
            allocator_traits_1329::deallocate(
                __split_buffer_size_layout_1534::__get_allocator(this as *mut __split_buffer_size_layout_1534),
                __split_buffer_size_layout_1534::__front_cap(this as *mut __split_buffer_size_layout_1534),
                __split_buffer_size_layout_1534::capacity(this as *const __split_buffer_size_layout_1534),
            );
        }
    }
}

impl __split_buffer_574b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ecee::__front_cap(this as *mut __split_buffer_size_layout_ecee).is_null() {
            allocator_traits_7979::deallocate(
                __split_buffer_size_layout_ecee::__get_allocator(this as *mut __split_buffer_size_layout_ecee),
                __split_buffer_size_layout_ecee::__front_cap(this as *mut __split_buffer_size_layout_ecee),
                __split_buffer_size_layout_ecee::capacity(this as *const __split_buffer_size_layout_ecee),
            );
        }
    }
}

impl __split_buffer_4704 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d70c::__front_cap(this as *mut __split_buffer_size_layout_d70c).is_null() {
            allocator_traits_allocator_ObjectProperty_ptr::deallocate(
                __split_buffer_size_layout_d70c::__get_allocator(this as *mut __split_buffer_size_layout_d70c),
                __split_buffer_size_layout_d70c::__front_cap(this as *mut __split_buffer_size_layout_d70c),
                __split_buffer_size_layout_d70c::capacity(this as *const __split_buffer_size_layout_d70c),
            );
        }
    }
}

impl __split_buffer_d456 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_2839::__front_cap(this as *mut __split_buffer_size_layout_2839).is_null() {
            allocator_traits_allocator_StructProperty_ptr::deallocate(
                __split_buffer_size_layout_2839::__get_allocator(this as *mut __split_buffer_size_layout_2839),
                __split_buffer_size_layout_2839::__front_cap(this as *mut __split_buffer_size_layout_2839),
                __split_buffer_size_layout_2839::capacity(this as *const __split_buffer_size_layout_2839),
            );
        }
    }
}

impl __split_buffer_InstanceType_9379 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5572::__front_cap(this as *mut __split_buffer_size_layout_5572).is_null() {
            allocator_traits_allocator_InstanceType::deallocate(
                __split_buffer_size_layout_5572::__get_allocator(this as *mut __split_buffer_size_layout_5572),
                __split_buffer_size_layout_5572::__front_cap(this as *mut __split_buffer_size_layout_5572),
                __split_buffer_size_layout_5572::capacity(this as *const __split_buffer_size_layout_5572),
            );
        }
    }
}

impl __split_buffer_TypedObject_11b7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_95c8::__front_cap(this as *mut __split_buffer_size_layout_95c8).is_null() {
            allocator_traits_allocator_TypedObject::deallocate(
                __split_buffer_size_layout_95c8::__get_allocator(this as *mut __split_buffer_size_layout_95c8),
                __split_buffer_size_layout_95c8::__front_cap(this as *mut __split_buffer_size_layout_95c8),
                __split_buffer_size_layout_95c8::capacity(this as *const __split_buffer_size_layout_95c8),
            );
        }
    }
}
