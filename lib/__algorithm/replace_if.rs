//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/replace_if.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::src::torque::implementation_visitor::FormatAssertSource_Lambda_1375;

#[inline]
pub unsafe fn replace_if___wrap_iter_i8_ptr_Lambda_i8(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __pred: FormatAssertSource_Lambda_1375,
    __new_value: *const i8,
) {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        if FormatAssertSource_Lambda_1375::call(&raw const __pred, *__first.op_deref() as u8) != 0 {
            *__first.op_deref() = *__new_value;
        }
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
    }
}
