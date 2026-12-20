// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/any_of.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::string::basic_string;
use crate::test_::common::copies::lib::__algorithm::find_if::{__find_if_2774, __find_if_2a8d};
use crate::third_party::googletest::src::googletest::src::gtest::{IsGlobPattern_Lambda, UnitTestFilter_MatchesName_Lambda};

#[inline]
pub unsafe fn __any_of_a3a4(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: *mut IsGlobPattern_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<i8>(__find_if_2a8d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_0388(
    __first: __wrap_iter<*const basic_string<i8>>,
    __last: __wrap_iter<*const basic_string<i8>>,
    __pred: *mut UnitTestFilter_MatchesName_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<basic_string<i8>>(__find_if_2774(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn any_of___wrap_iter_const_i8_ptr_Lambda(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    mut __pred: IsGlobPattern_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_a3a4(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of_058e(
    __first: __wrap_iter<*const basic_string<i8>>,
    __last: __wrap_iter<*const basic_string<i8>>,
    mut __pred: UnitTestFilter_MatchesName_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_0388(__first, __last, &raw mut __pred, proj)
}
