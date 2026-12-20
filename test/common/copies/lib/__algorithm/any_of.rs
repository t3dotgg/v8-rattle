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
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, op_eq___wrap_iter_const_i8_ptr_ref,
};
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_const_string_ptr_ref;
use crate::test_::common::copies::lib::__algorithm::find_if::{__find_if_2774, __find_if_2a8d};
use crate::third_party::googletest::src::googletest::src::gtest::{IsGlobPattern_Lambda, UnitTestFilter_MatchesName_Lambda};

#[inline]
pub unsafe fn __any_of_a3a4(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __pred: *mut IsGlobPattern_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_i8_ptr_ref(__find_if_2a8d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_0388(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    __pred: *mut UnitTestFilter_MatchesName_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_string_ptr_ref(__find_if_2774(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn any_of___wrap_iter_const_i8_ptr_Lambda(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    mut __pred: IsGlobPattern_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_a3a4(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn any_of_058e(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    mut __pred: UnitTestFilter_MatchesName_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_0388(__first, __last, &raw mut __pred, &raw mut proj)
}
