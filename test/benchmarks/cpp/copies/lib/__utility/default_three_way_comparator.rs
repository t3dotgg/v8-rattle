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
    _CmpUnspecifiedParam, __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_170a7,
    __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
};
use crate::lib::string::{op_cmp_i8_char_traits_i8_allocator_i8, string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_i8_array_string {
    pub _empty: u8,
}

impl __default_three_way_comparator_i8_array_string {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 17], __rhs: *const string) -> i32 {
        let res = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_170a7(
            _CmpUnspecifiedParam { _empty: 0 },
            op_cmp_i8_char_traits_i8_allocator_i8(__rhs, __lhs as *const i8),
        );
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}
