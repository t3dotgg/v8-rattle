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

use crate::lib::algorithm::{__equal_impl_ptr, __equal_to, __unwrap_iter};
use crate::lib::functional::__identity;
use crate::lib::string::string;
use crate::lib::type_traits::__invoke_identity;
use crate::test_::cctest::copies::lib::type_traits::__invoke;

#[inline]
pub unsafe fn __equal_iter_impl(
    mut __first1: *mut string,
    __last1: *mut string,
    mut __first2: *const string,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke(
            __pred,
            __invoke_identity::<*mut string>(__proj1, __first1),
            __invoke_identity::<*const string>(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn equal_with_pred(
    __first1: *mut string,
    __last1: *mut string,
    __first2: *const string,
    __last2: *const string,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_ptr::<*mut string, *const string, __equal_to, __identity, __equal_to>(
        __unwrap_iter::<*mut string>(__first1),
        __unwrap_iter::<*mut string>(__last1),
        __unwrap_iter::<*const string>(__first2),
        __unwrap_iter::<*const string>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal(
    __first1: *mut string,
    __last1: *mut string,
    __first2: *const string,
    __last2: *const string,
) -> bool {
    equal_with_pred(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
