//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h

use crate::lib::__optional::optional::optional_i32;

#[inline]
pub unsafe fn op_eq_i32_i32_0(__x: *const optional_i32, __y: *const optional_i32) -> bool {
    if (*__x).__Cr_to_bool_const_7d003() != (*__y).__Cr_to_bool_const_7d003() {
        return false;
    }
    if !(*__x).__Cr_to_bool_const_7d003() {
        return true;
    }
    *optional_i32::__Cr_op_deref_const_d203b(__x) == *optional_i32::__Cr_op_deref_const_d203b(__y)
}
