//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h

use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_258_7fa05;
use crate::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::types::Type;

#[inline]
pub unsafe fn op_eq_const_Type_ptr_2185(__x: *const vector_const_Type_ptr, __y: *const vector_const_Type_ptr) -> bool {
    let sz: usize = vector_const_Type_ptr::size(__x);
    sz == vector_const_Type_ptr::size(__y)
        && __Cr_equal_T_T_T_258_7fa05::<*const Type>(
            vector_const_Type_ptr::begin_const(__x),
            vector_const_Type_ptr::end_const(__x),
            vector_const_Type_ptr::begin_const(__y),
        )
}
