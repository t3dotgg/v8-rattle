//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/replace.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::torque::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_i8_ptr_ref;

#[inline]
pub unsafe fn replace___wrap_iter_i8_ptr_i8(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __old_value: *const i8,
    __new_value: *const i8,
) {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        if *__first.__Cr_op_deref_const_4a3bd() == *__old_value {
            *__first.__Cr_op_deref_const_4a3bd() = *__new_value;
        }
        __wrap_iter_i8_ptr::__Cr_op_inc_1e9c2(&raw mut __first);
    }
}
