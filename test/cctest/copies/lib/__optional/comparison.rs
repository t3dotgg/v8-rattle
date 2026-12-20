//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::optional::optional_usize;

#[inline]
pub unsafe fn op_eq_usize_usize_0(__v: *const usize, __x: *const optional_usize) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_914d6() {
        return *__v == *optional_usize::__Cr_op_deref_const_fee27(__x);
    }
    false
}
