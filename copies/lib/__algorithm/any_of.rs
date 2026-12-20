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

use crate::copies::lib::__algorithm::find_if::__find_if_20f0;
use crate::lib::__algorithm::all_of::__all_of_b2a9_Lambda;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};

#[inline]
pub unsafe fn __any_of_8fdd(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: *mut __all_of_b2a9_Lambda,
    __proj: __identity,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<i8>(__find_if_20f0(__first, __last, __pred, __proj), __last)
}
