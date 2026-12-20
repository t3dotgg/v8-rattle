// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::lib::__functional::identity::__identity;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::src::torque::copies::lib::__algorithm::find_if::{
    __find_if_Type_ptr_ptr_3482, __find_if_const_i8_ptr_ptr_7357, __find_if_const_i8_ptr_ptr_b40b,
};
use crate::src::torque::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_5859, __rewrap_iter_const_i8_ptr_ptr_8184, __unwrap_iter_68ea, __unwrap_iter_const_i8_ptr_ptr_5734,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_Type_ptr_ptr;
use crate::src::torque::copies::lib::string_view::op_eq_i8_char_traits_i8_1;
use crate::src::torque::types::Type;

// generic implementation
#[inline]
pub unsafe fn __find_generic_const_i8_ptr_ptr_09ec(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const string,
    __proj: *mut __identity,
) -> *const *const i8 {
    __find_if_const_i8_ptr_ptr_7357(
        __first,
        __last,
        &mut __find_generic_const_i8_ptr_ptr_09ec_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_const_i8_ptr_ptr_62c5(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const string_view,
    __proj: *mut __identity,
) -> *const *const i8 {
    __find_if_const_i8_ptr_ptr_b40b(
        __first,
        __last,
        &mut __find_generic_const_i8_ptr_ptr_62c5_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_Type_ptr_ptr_740c(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __value: *const *const Type,
    __proj: *mut __identity,
) -> *mut *const Type {
    __find_if_Type_ptr_ptr_3482(__first, __last, &mut __find_generic_Type_ptr_ptr_740c_Lambda { __value }, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_i8_ptr_ptr_62c5_Lambda {
    pub __value: *const string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_i8_ptr_ptr_09ec_Lambda {
    pub __value: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_Type_ptr_ptr_740c_Lambda {
    pub __value: *const *const Type,
}

impl __find_generic_const_i8_ptr_ptr_09ec_Lambda {
    #[inline]
    pub unsafe fn call_i8_ptr_ref(this: *const Self, __val: *const i8) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8((*this).__value, __val)
    }
}

impl __find_generic_const_i8_ptr_ptr_62c5_Lambda {
    #[inline]
    pub unsafe fn call_i8_ptr_ref(this: *const Self, __val: *const i8) -> bool {
        op_eq_i8_char_traits_i8_1(*(*this).__value, string_view::__Cr_new_i8_ptr_5b92d(__val))
    }
}

impl __find_generic_Type_ptr_ptr_740c_Lambda {
    #[inline]
    pub unsafe fn call_Type_ptr_ref(this: *const Self, __val: *const Type) -> bool { __val == *(*this).__value }
}

#[inline]
pub unsafe fn __find_const_i8_ptr_ptr_44de(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const string,
    __proj: *mut __identity,
) -> *const *const i8 {
    __find_generic_const_i8_ptr_ptr_09ec(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_const_i8_ptr_ptr_7599(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const string_view,
    __proj: *mut __identity,
) -> *const *const i8 {
    __find_generic_const_i8_ptr_ptr_62c5(__first, __last, __value, __proj)
}

// trivially equality comparable implementations
#[inline]
pub unsafe fn __find_const_Type_ptr_af47(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __value: *const *const Type,
    p4: __identity,
) -> *mut *const Type {
    let mut proj = rt::room!(__identity);
    __find_generic_Type_ptr_ptr_740c(__first, __last, __value, &raw mut proj)
}

// public API
#[inline]
pub unsafe fn find_const_i8_ptr_ptr_string(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const string,
) -> *const *const i8 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_const_i8_ptr_ptr_8184(
        __first,
        __find_const_i8_ptr_ptr_44de(
            __unwrap_iter_const_i8_ptr_ptr_5734(__first),
            __unwrap_iter_const_i8_ptr_ptr_5734(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_const_i8_ptr_ptr_string_view(
    __first: *const *const i8,
    __last: *const *const i8,
    __value: *const string_view,
) -> *const *const i8 {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_const_i8_ptr_ptr_8184(
        __first,
        __find_const_i8_ptr_ptr_7599(
            __unwrap_iter_const_i8_ptr_ptr_5734(__first),
            __unwrap_iter_const_i8_ptr_ptr_5734(__last),
            __value,
            &raw mut proj,
        ),
    )
}

#[inline]
pub unsafe fn find_7944(
    __first: __wrap_iter_Type_ptr_ptr,
    __last: __wrap_iter_Type_ptr_ptr,
    __value: *const *const Type,
) -> __wrap_iter_Type_ptr_ptr {
    let proj = rt::room!(__identity);
    __rewrap_iter_5859(
        __first,
        __find_const_Type_ptr_af47(__unwrap_iter_68ea(__first), __unwrap_iter_68ea(__last), __value, proj),
    )
}
