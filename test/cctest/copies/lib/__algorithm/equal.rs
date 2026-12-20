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
use crate::lib::__algorithm::unwrap_iter::__Cr___unwrap_iter_T_62_5a597;
use crate::lib::__functional::identity::__identity;
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::lib::string::basic_string;
use crate::test_::cctest::copies::lib::__type_traits::invoke::__invoke___equal_to_ref_b500;

#[inline]
pub unsafe fn __equal_iter_impl_string_ptr_6f9b(
    mut __first1: *mut basic_string<i8>,
    __last1: *mut basic_string<i8>,
    mut __first2: *const basic_string<i8>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_b500(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(__proj1, __first1),
            __invoke___identity_ref::<*const basic_string<i8>>(__proj2, __first2),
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
    __first1: *mut basic_string<i8>,
    __last1: *mut basic_string<i8>,
    __first2: *const basic_string<i8>,
    __last2: *const basic_string<i8>,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_string_ptr_6f9b(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn equal_string_ptr_68a5(
    __first1: *mut basic_string<i8>,
    __last1: *mut basic_string<i8>,
    __first2: *const basic_string<i8>,
    __last2: *const basic_string<i8>,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_string_ptr_811f(
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const basic_string<i8>>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const basic_string<i8>>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_string_ptr_const_string_ptr(
    __first1: *mut basic_string<i8>,
    __last1: *mut basic_string<i8>,
    __first2: *const basic_string<i8>,
    __last2: *const basic_string<i8>,
) -> bool {
    equal_string_ptr_68a5(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
