// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/for_each.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__type_traits::invoke::{__Cr___invoke_fn_ref_T_88_8ddcf, __invoke___identity_ref};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Environment;

#[inline]
pub unsafe fn __for_each<T: Copy>(
    mut __first: __wrap_iter<*const *mut T>,
    __last: __wrap_iter<*const *mut T>,
    __func: *mut Option<unsafe fn(*mut T)>,
    __proj: *mut __identity,
) -> __wrap_iter<*const *mut T> {
    while !__Cr_op_eq_T_T_1f82b::<*mut T>(__first, __last) {
        __Cr___invoke_fn_ref_T_88_8ddcf::<T>(
            *__func,
            *__invoke___identity_ref::<*const *mut T>(*__proj, __first.op_deref()),
        );
        __wrap_iter::<*const *mut T>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_e204(
    mut __first: reverse_iterator<__wrap_iter<*mut *mut Environment>>,
    __last: reverse_iterator<__wrap_iter<*mut *mut Environment>>,
    __func: *mut Option<unsafe fn(*mut Environment)>,
    __proj: *mut __identity,
) -> reverse_iterator<__wrap_iter<*mut *mut Environment>> {
    while __Cr_op_ne_T_T_222_5f9c1::<*mut Environment>(__first, __last) {
        __Cr___invoke_fn_ref_T_88_8ddcf::<Environment>(
            *__func,
            *__invoke___identity_ref::<*mut *mut Environment>(*__proj, __first.__Cr_op_deref_const_390b9()),
        );
        reverse_iterator::<__wrap_iter<*mut *mut Environment>>::__Cr_op_inc_993af(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn for_each<T: Copy>(
    __first: __wrap_iter<*const *mut T>,
    __last: __wrap_iter<*const *mut T>,
    mut __f: Option<unsafe fn(*mut T)>,
) -> Option<unsafe fn(*mut T)> {
    let mut proj = rt::room!(__identity);
    __for_each::<T>(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_0944(
    __first: reverse_iterator<__wrap_iter<*mut *mut Environment>>,
    __last: reverse_iterator<__wrap_iter<*mut *mut Environment>>,
    mut __f: Option<unsafe fn(*mut Environment)>,
) -> Option<unsafe fn(*mut Environment)> {
    let mut proj = rt::room!(__identity);
    __for_each_e204(__first, __last, &raw mut __f, &raw mut proj);
    __f
}
