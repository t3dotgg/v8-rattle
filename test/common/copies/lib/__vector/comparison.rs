//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h

use crate::lib::__algorithm::lexicographical_compare_three_way::lexicographical_compare_three_way_2e01;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__compare::synth_three_way::__synth_three_way;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;

#[inline]
pub unsafe fn op_cmp_u16_allocator_u16(
    __x: *const __Cr_vector_u16_afb8d,
    __y: *const __Cr_vector_u16_afb8d,
) -> strong_ordering {
    lexicographical_compare_three_way_2e01(
        __Cr_vector_u16_afb8d::begin_const(__x),
        __Cr_vector_u16_afb8d::end_const(__x),
        __Cr_vector_u16_afb8d::begin_const(__y),
        __Cr_vector_u16_afb8d::end_const(__y),
        __synth_three_way,
    )
}
