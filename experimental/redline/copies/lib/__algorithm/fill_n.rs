//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::experimental::redline::core_::builder::JsType;
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__utility::convert_to_integral::__Cr___convert_to_integral_usize_33f73;

#[inline]
pub unsafe fn __fill_n_f64_ptr_usize_f64_0(mut __first: *mut f64, mut __n: usize, __value: *const f64) -> *mut f64 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_f32_ptr_usize_f32_0(mut __first: *mut f32, mut __n: usize, __value: *const f32) -> *mut f32 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_JsType_ptr_usize_JsType_0(
    mut __first: *mut JsType,
    mut __n: usize,
    __value: *const JsType,
) -> *mut JsType {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_Binding_ptr_ptr_90e7(
    mut __first: *mut *mut Binding,
    mut __n: usize,
    __value: *const *mut Binding,
) -> *mut *mut Binding {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_Node_ptr_ptr_usize_Node_ptr_0(
    mut __first: *mut *mut Node,
    mut __n: usize,
    __value: *const *mut Node,
) -> *mut *mut Node {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_Scope_ptr_ptr_usize_Scope_ptr_0(
    mut __first: *mut *mut Scope,
    mut __n: usize,
    __value: *const *mut Scope,
) -> *mut *mut Scope {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn fill_n_f64_ptr_usize_f64(__first: *mut f64, __n: usize, __value: *const f64) -> *mut f64 {
    __fill_n_f64_ptr_usize_f64_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_f32_ptr_usize_f32(__first: *mut f32, __n: usize, __value: *const f32) -> *mut f32 {
    __fill_n_f32_ptr_usize_f32_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_JsType_ptr_usize_JsType(__first: *mut JsType, __n: usize, __value: *const JsType) -> *mut JsType {
    __fill_n_JsType_ptr_usize_JsType_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_Binding_ptr_ptr_dd5f(
    __first: *mut *mut Binding,
    __n: usize,
    __value: *const *mut Binding,
) -> *mut *mut Binding {
    __fill_n_Binding_ptr_ptr_90e7(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_Node_ptr_ptr_usize_Node_ptr(
    __first: *mut *mut Node,
    __n: usize,
    __value: *const *mut Node,
) -> *mut *mut Node {
    __fill_n_Node_ptr_ptr_usize_Node_ptr_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_Scope_ptr_ptr_usize_Scope_ptr(
    __first: *mut *mut Scope,
    __n: usize,
    __value: *const *mut Scope,
) -> *mut *mut Scope {
    __fill_n_Scope_ptr_ptr_usize_Scope_ptr_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}
