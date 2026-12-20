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
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81,
    __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_e599c, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6,
    __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_f3339, strong_ordering, weak_ordering,
};
use crate::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_958c5, __default_three_way_comparator_64ee,
};
use crate::lib::__utility::pair::pair;
use crate::lib::string::{op_cmp_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::torque::copies::lib::__utility::pair::op_cmp_TorqueMacro_ptr_8c0f;
use crate::src::torque::declarable::TorqueMacro;
use crate::src::torque::source_positions::SourceId;

impl __default_three_way_comparator_64ee {
    #[inline]
    pub unsafe fn call_pair_TorqueMacro_ptr_SourceId_ref(
        __lhs: pair<*mut TorqueMacro, SourceId>,
        __rhs: pair<*mut TorqueMacro, SourceId>,
    ) -> i32 {
        let res: weak_ordering = op_cmp_TorqueMacro_ptr_8c0f(__lhs, __rhs);
        if __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_f3339(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_e599c(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_958c5<string, string> {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_ee37c(__lhs: *const string, __rhs: *const string) -> i32 {
        let res: strong_ordering = op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}
