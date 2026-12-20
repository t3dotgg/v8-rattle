// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_first_of.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};

#[inline]
pub unsafe fn __find_first_of_ce_5cbe(
    mut __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: __equal_to,
) -> __wrap_iter_const_i8_ptr {
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first1, __last1) {
        let mut j = __first2;
        while j != __last2 {
            if __pred.call_i8_i8(*__first1.__Cr_op_deref_const_ec9da(), *j) {
                return __first1;
            }
            j = j.add(1);
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first1);
    }
    __last1
}

#[inline]
pub unsafe fn find_first_of___wrap_iter_const_i8_ptr_i8_ptr(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *mut i8,
    __last2: *mut i8,
) -> __wrap_iter_const_i8_ptr {
    __find_first_of_ce_5cbe(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
