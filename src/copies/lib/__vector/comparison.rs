//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h

use crate::lib::__vector::vector::vector_string;
use crate::src::copies::lib::__algorithm::equal::{equal_2493, equal_df28};
use crate::src::copies::lib::__vector::vector::vector_u32;

#[inline]
pub unsafe fn op_eq_string_allocator_string(__x: *const vector_string, __y: *const vector_string) -> bool {
    let sz = vector_string::__Cr_size_const_b1cb9(__x);
    sz == vector_string::__Cr_size_const_b1cb9(__y)
        && equal_df28(
            vector_string::__Cr_begin_const_912fb(__x),
            vector_string::__Cr_end_const_a4519(__x),
            vector_string::__Cr_begin_const_912fb(__y),
        )
}

#[inline]
pub unsafe fn op_eq_u32_allocator_u32(__x: *const vector_u32, __y: *const vector_u32) -> bool {
    let sz = vector_u32::size(__x);
    sz == vector_u32::size(__y)
        && equal_2493(vector_u32::begin_const(__x), vector_u32::end_const(__x), vector_u32::begin_const(__y))
}
