//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::optional::__Cr_optional_15d95;

#[inline]
pub unsafe fn op_eq_usize_usize_0(__v: *const usize, __x: *const __Cr_optional_15d95<usize>) -> bool {
    if (*__x).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return *__v == *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(__x);
    }
    false
}
