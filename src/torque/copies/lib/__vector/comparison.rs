//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h

use crate::src::torque::copies::lib::__algorithm::equal::equal_6a0a;
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;

#[inline]
pub unsafe fn op_eq_const_Type_ptr_2185(__x: *const vector_const_Type_ptr, __y: *const vector_const_Type_ptr) -> bool {
    let sz = vector_const_Type_ptr::size(__x);
    sz == vector_const_Type_ptr::size(__y)
        && equal_6a0a(
            vector_const_Type_ptr::begin_const(__x),
            vector_const_Type_ptr::end_const(__x),
            vector_const_Type_ptr::begin_const(__y),
        )
}
