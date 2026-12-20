// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/equal.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__functional::identity::__identity;
use crate::lib::string::string;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_const_string_ptr_981d, __unwrap_iter_string_ptr_a0a5,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364,
    __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335,
};
use crate::test_::cctest::copies::lib::__type_traits::invoke::__invoke___equal_to_ref_b500;

#[inline]
pub unsafe fn __equal_iter_impl_string_ptr_6f9b(
    mut __first1: *mut string,
    __last1: *mut string,
    mut __first2: *const string,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_b500(
            *__pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(*__proj1, __first1),
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_impl_1_string_ptr_811f(
    __first1: *mut string,
    __last1: *mut string,
    __first2: *const string,
    __last2: *const string,
    __comp: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    __equal_iter_impl_string_ptr_6f9b(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn equal_string_ptr_68a5(
    __first1: *mut string,
    __last1: *mut string,
    __first2: *const string,
    __last2: *const string,
    mut __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_string_ptr_811f(
        __unwrap_iter_string_ptr_a0a5(__first1),
        __unwrap_iter_string_ptr_a0a5(__last1),
        __unwrap_iter_const_string_ptr_981d(__first2),
        __unwrap_iter_const_string_ptr_981d(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_string_ptr_const_string_ptr(
    __first1: *mut string,
    __last1: *mut string,
    __first2: *const string,
    __last2: *const string,
) -> bool {
    equal_string_ptr_68a5(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
