// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/none_of.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::src::torque::copies::lib::__algorithm::any_of::{__any_of_43e1, __any_of_aa0c};
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_ExternMacro_ptr_ptr;
use crate::src::torque::layout_loader::ExpressionKey_Lambda;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1469;

#[inline]
pub unsafe fn none_of___wrap_iter_const_i8_ptr_Lambda(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    mut __pred: ExpressionKey_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_aa0c(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn none_of_da6b(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    mut __pred: NameOverloads_Lambda_1469,
) -> bool {
    let mut proj = rt::room!(__identity);
    !__any_of_43e1(__first, __last, &raw mut __pred, &raw mut proj)
}
