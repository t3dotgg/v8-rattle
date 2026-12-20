// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/adjacent_find.h

use crate::lib::__algorithm::adjacent_find::__adjacent_find_b1ab;
use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_i8_ptr, __wrap_iter_string_ptr, __wrap_iter_usize_ptr};
use crate::src::copies::lib::__iterator::wrap_iter::{op_eq___wrap_iter_i8_ptr_ref, op_eq___wrap_iter_string_ptr_ref};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335, __invoke___identity_ref_i8_ref,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __invoke___equal_to_ref_f4e7, __invoke___equal_to_ref_i8_ref_i8_ref,
};

#[inline]
pub unsafe fn __adjacent_find_52a8(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter_i8_ptr {
    if op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut i) as *const __wrap_iter_i8_ptr;
        op_eq___wrap_iter_i8_ptr_ref(*p_1, __last)
    } {
        if __invoke___equal_to_ref_i8_ref_i8_ref(
            __pred,
            *__invoke___identity_ref_i8_ref(__proj, __first.__Cr_op_deref_const_31ed8()),
            *__invoke___identity_ref_i8_ref(__proj, i.__Cr_op_deref_const_31ed8()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_5070(
    mut __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __pred: *mut __equal_to,
    __proj: *mut __identity,
) -> __wrap_iter_string_ptr {
    if op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut i) as *const __wrap_iter_string_ptr;
        op_eq___wrap_iter_string_ptr_ref(*p_1, __last)
    } {
        if __invoke___equal_to_ref_f4e7(
            *__pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                __first.__Cr_op_deref_const_52dff(),
            ),
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
                *__proj,
                i.__Cr_op_deref_const_52dff(),
            ),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn adjacent_find___wrap_iter_usize_ptr___equal_to(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __pred: __equal_to,
) -> __wrap_iter_usize_ptr {
    let proj = rt::room!(__identity);
    __adjacent_find_b1ab(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn adjacent_find___wrap_iter_usize_ptr(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
) -> __wrap_iter_usize_ptr {
    adjacent_find___wrap_iter_usize_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}
