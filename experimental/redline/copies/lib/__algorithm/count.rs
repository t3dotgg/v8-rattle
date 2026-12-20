// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/count.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_string_ptr, op_eq___wrap_iter_const_i8_ptr_ref,
};
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::lib::string::op_eq_i8_char_traits_i8_allocator_i8;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_string_ptr_ref;
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335;

// generic implementation
#[inline]
pub unsafe fn __count_e337(
    mut __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __value: *const i8,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
        if *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
            __proj,
            __first.__Cr_op_deref_const_ec9da(),
        ) == *__value
        {
            r = r.wrapping_add(1);
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_3377(
    mut __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 18],
    __proj: *mut __identity,
) -> isize {
    let mut r: isize = 0;
    while !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        if op_eq_i8_char_traits_i8_allocator_i8(
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                __first.__Cr_op_deref_const_52dff(),
            ),
            __value as *const i8,
        ) {
            r = r.wrapping_add(1);
        }
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn count___wrap_iter_const_i8_ptr_i8(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __value: *const i8,
) -> isize {
    let proj = rt::room!(__identity);
    __count_e337(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count___wrap_iter_string_ptr_i8_array(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __value: *const [i8; 18],
) -> isize {
    let mut proj = rt::room!(__identity);
    __count_3377(__first, __last, __value, &raw mut proj)
}
