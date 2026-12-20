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

use crate::lib::__algorithm::all_of::__all_of_b2a9_Lambda;
use crate::lib::__algorithm::find_if::__find_if_20f0;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};

#[inline]
pub unsafe fn __any_of_8fdd(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __pred: *mut __all_of_b2a9_Lambda,
    __proj: *mut __identity,
) -> bool {
    !op_eq___wrap_iter_const_i8_ptr_ref(__find_if_20f0(__first, __last, __pred, __proj), __last)
}
