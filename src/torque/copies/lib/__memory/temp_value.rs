//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::lib::__memory::allocator::allocator_string;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_string;
use crate::lib::__memory::temp_value::__temp_value_string_allocator_string;
use crate::lib::string::string;
use crate::src::torque::ast::Identifier;
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_Identifier_ptr, allocator_const_JsonObject_ptr, allocator_const_Type_ptr,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Identifier_ptr, allocator_traits_allocator_const_JsonObject_ptr,
    allocator_traits_allocator_const_Type_ptr,
};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::types::Type;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_8598 {
    pub __v: *const JsonObject,
    pub __a: *mut allocator_const_JsonObject_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_const_Type_ptr_db03 {
    pub __v: *const Type,
    pub __a: *mut allocator_const_Type_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_Identifier_ptr_f773 {
    pub __v: *mut Identifier,
    pub __a: *mut allocator_Identifier_ptr,
}

impl __temp_value_8598 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *const JsonObject { &raw mut (*this).__v }
}

impl __temp_value_const_Type_ptr_db03 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *const Type { &raw mut (*this).__v }
}

impl __temp_value_Identifier_ptr_f773 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut *mut Identifier { &raw mut (*this).__v }
}

impl __temp_value_8598 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *const JsonObject { Self::__addr(this) }
}

impl __temp_value_const_Type_ptr_db03 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *const Type { Self::__addr(this) }
}

impl __temp_value_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_get_a2232(this: *mut Self) -> *mut string { Self::__Cr___addr_8dadf(this) }
}

impl __temp_value_Identifier_ptr_f773 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut *mut Identifier { Self::__addr(this) }
}

impl __temp_value_8598 {
    #[inline]
    pub unsafe fn ctor_JsonObject_ptr_ref(
        this: *mut Self,
        __alloc: *mut allocator_const_JsonObject_ptr,
        __args: *const JsonObject,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_const_JsonObject_ptr::construct_c466(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_const_Type_ptr_db03 {
    #[inline]
    pub unsafe fn ctor_const_Type_ptr(this: *mut Self, __alloc: *mut allocator_const_Type_ptr, __args: *const Type) {
        (*this).__a = __alloc;
        allocator_traits_allocator_const_Type_ptr::construct_const_Type_ptr_const_Type_ptr_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_string_allocator_string {
    #[inline]
    pub unsafe fn __Cr_ctor_string_allocator_string_ref_string_ref_47_cdb6f(
        this: *mut Self,
        __alloc: *mut allocator_string,
        __args: *mut string,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_fa6d3(*(*this).__a, Self::__Cr___addr_8dadf(this), __args);
    }
}

impl __temp_value_Identifier_ptr_f773 {
    #[inline]
    pub unsafe fn ctor_Identifier_ptr(
        this: *mut Self,
        __alloc: *mut allocator_Identifier_ptr,
        __args: *mut Identifier,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_Identifier_ptr::construct_Identifier_ptr_Identifier_ptr_0(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}
