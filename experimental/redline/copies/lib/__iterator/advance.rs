// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::convert_to_integral::__Cr___convert_to_integral_isize_0cb1d;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;

#[inline]
pub unsafe fn __advance___wrap_iter_const_string_ptr(
    __i: *mut __wrap_iter_const_string_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_string_ptr::__Cr_op_add_assign_isize_5e9bc(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_JsType_ptr(
    __i: *mut __wrap_iter_JsType_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_JsType_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_WasmType_ptr(
    __i: *mut __wrap_iter_WasmType_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_WasmType_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_Expression_ptr_ptr(
    __i: *mut __wrap_iter_Expression_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_Expression_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_Node_ptr_ptr(
    __i: *mut __wrap_iter_Node_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_Node_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_Statement_ptr_ptr(
    __i: *mut __wrap_iter_Statement_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_Statement_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_3fd4(
    __i: *mut __wrap_iter_const_Statement_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_Statement_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_SwitchCase_ptr_ptr(
    __i: *mut __wrap_iter_SwitchCase_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_SwitchCase_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_70b1(
    __i: *mut __wrap_iter_VariableDeclarator_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_VariableDeclarator_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_0870(
    __i: *mut __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_pair_Slot_Statement_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_string_ptr(
    __i: *mut __wrap_iter_string_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_string_ptr::__Cr_op_add_assign_isize_1f751(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_u32_ptr(__i: *mut __wrap_iter_u32_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_u32_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn advance_da4c(__i: *mut __wrap_iter_const_string_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_string_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_386d(__i: *mut __wrap_iter_JsType_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_JsType_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_fc74(__i: *mut __wrap_iter_WasmType_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_WasmType_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_8702(__i: *mut __wrap_iter_Expression_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_Expression_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_c233(__i: *mut __wrap_iter_Node_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_Node_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_dd1d(__i: *mut __wrap_iter_Statement_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_Statement_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_36ca(__i: *mut __wrap_iter_const_Statement_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_3fd4(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_8c5a(__i: *mut __wrap_iter_SwitchCase_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_SwitchCase_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_1394(__i: *mut __wrap_iter_VariableDeclarator_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_70b1(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_b27a(__i: *mut __wrap_iter_pair_Slot_Statement_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_0870(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_f8ca(__i: *mut __wrap_iter_string_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_string_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_9690(__i: *mut __wrap_iter_u32_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_u32_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}
