//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h

use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_258_bc23d;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_string};
use crate::src::copies::lib::__algorithm::equal::equal_df28;

#[inline]
pub unsafe fn op_eq<_Tp: Copy>(
    __x: *const __Cr_vector_a38e9<_Tp, allocator<_Tp>>,
    __y: *const __Cr_vector_a38e9<_Tp, allocator<_Tp>>,
) -> bool {
    let sz = __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::size(__x);
    sz == __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::size(__y)
        && __Cr_equal_T_T_T_258_bc23d::<_Tp>(
            __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::begin_const(__x),
            __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::end_const(__x),
            __Cr_vector_a38e9::<_Tp, allocator<_Tp>>::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_string_allocator_string(__x: *const vector_string, __y: *const vector_string) -> bool {
    let sz = vector_string::size(__x);
    sz == vector_string::size(__y)
        && equal_df28(vector_string::begin_const(__x), vector_string::end_const(__x), vector_string::begin_const(__y))
}
