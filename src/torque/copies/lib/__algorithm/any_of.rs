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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::find_if::{
    __find_if_345d, __find_if_733b, __find_if_a270, __find_if_d98d,
};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::implementation_visitor::ReportAllUnusedMacros_Lambda;
use crate::src::torque::layout_loader::ExpressionKey_Lambda;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1469;
use crate::src::torque::utils::ContainsUpperCase_Lambda;

#[inline]
pub unsafe fn __any_of_aa0c(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: *mut ExpressionKey_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<i8>(__find_if_733b(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_ff12(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: *mut ContainsUpperCase_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<i8>(__find_if_345d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_43e1(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __pred: *mut NameOverloads_Lambda_1469,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__find_if_a270(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn __any_of_ae99(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut ReportAllUnusedMacros_Lambda,
    __proj: *mut __identity,
) -> bool {
    !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__find_if_d98d(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn any_of___wrap_iter_const_i8_ptr_Lambda(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    mut __pred: ContainsUpperCase_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_ff12(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn any_of___wrap_iter_string_ptr_Lambda(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    mut __pred: ReportAllUnusedMacros_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __any_of_ae99(__first, __last, &raw mut __pred, &raw mut proj)
}
