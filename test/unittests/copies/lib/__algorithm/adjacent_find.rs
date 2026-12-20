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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::{__invoke___equal_to_ref_i8_ref_i8_ref_88, __invoke___identity_ref};
use crate::lib::string::string;
use crate::test_::unittests::copies::lib::__type_traits::invoke::__invoke___equal_to_ref_f4e7;

#[inline]
pub unsafe fn __adjacent_find_52a8(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut i8> {
    if __Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut i8>;
        __Cr_op_eq_T_T_bc68b::<i8>(*p_1, __last)
    } {
        if __invoke___equal_to_ref_i8_ref_i8_ref_88(
            __pred,
            *__invoke___identity_ref::<*mut i8>(__proj, __first.op_deref()),
            *__invoke___identity_ref::<*mut i8>(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_5070(
    mut __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut string> {
    if __Cr_op_eq_T_T_bc68b::<string>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut string>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut string>;
        __Cr_op_eq_T_T_bc68b::<string>(*p_1, __last)
    } {
        if __invoke___equal_to_ref_f4e7(
            __pred,
            __invoke___identity_ref::<*mut string>(__proj, __first.op_deref()),
            __invoke___identity_ref::<*mut string>(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn adjacent_find___wrap_iter_usize_ptr___equal_to(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __pred: __equal_to,
) -> __wrap_iter<*mut usize> {
    let proj = rt::room!(__identity);
    __adjacent_find_b1ab(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn adjacent_find___wrap_iter_usize_ptr(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
) -> __wrap_iter<*mut usize> {
    adjacent_find___wrap_iter_usize_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}
