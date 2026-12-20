//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
};
use crate::lib::__utility::default_three_way_comparator::__Cr___default_three_way_comparator_958c5;
use crate::lib::__vector::vector::vector_u16;
use crate::test_::common::copies::lib::__vector::comparison::op_cmp_u16_allocator_u16;

impl __Cr___default_three_way_comparator_958c5<vector_u16, vector_u16> {
    #[inline]
    pub unsafe fn call_vector_u16_ref(__lhs: *const vector_u16, __rhs: *const vector_u16) -> i32 {
        let res = op_cmp_u16_allocator_u16(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}
