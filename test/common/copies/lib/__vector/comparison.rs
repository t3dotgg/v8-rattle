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
use crate::lib::__vector::vector::vector_u16;

#[inline]
pub unsafe fn op_cmp_u16_allocator_u16(__x: *const vector_u16, __y: *const vector_u16) -> strong_ordering {
    lexicographical_compare_three_way_2e01(
        vector_u16::begin_const(__x),
        vector_u16::end_const(__x),
        vector_u16::begin_const(__y),
        vector_u16::end_const(__y),
        __synth_three_way,
    )
}
