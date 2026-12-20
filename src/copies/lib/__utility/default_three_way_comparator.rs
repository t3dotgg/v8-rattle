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
    __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4, __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_49874,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185, __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_0298f,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_51a15, __Cr___default_three_way_comparator_958c5,
    __default_three_way_comparator_363a, __default_three_way_comparator_7e1f,
    __default_three_way_comparator_const_i8_ptr_string, __default_three_way_comparator_pair_isize_isize_1b46,
    __default_three_way_comparator_pair_usize_usize_c0c0, __default_three_way_comparator_string_view_string_view,
};
use crate::lib::__utility::pair::pair;
use crate::lib::string::{basic_string, op_cmp_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{__Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96, basic_string_view};
use crate::lib::tuple::{tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__utility::pair::{
    op_cmp_Node_ptr_usize_Node_ptr_usize, op_cmp_i32_String16_i32_String16, op_cmp_isize_isize_isize_isize,
    op_cmp_usize_usize_usize_usize,
};
use crate::src::copies::lib::tuple::{op_cmp_SlotKind_i32_3c1c, op_cmp_ValueNode_ptr_3f89};
use crate::src::inspector::string_16::String16;

impl __Cr___default_three_way_comparator_51a15<f64> {
    #[inline]
    pub unsafe fn call_f64(__lhs: f64, __rhs: f64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<i32> {
    #[inline]
    pub unsafe fn call_i32(__lhs: i32, __rhs: i32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<isize> {
    #[inline]
    pub unsafe fn call_isize(__lhs: isize, __rhs: isize) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<u8> {
    #[inline]
    pub unsafe fn call_u8(__lhs: u8, __rhs: u8) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<u32> {
    #[inline]
    pub unsafe fn call_u32(__lhs: u32, __rhs: u32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_51a15<usize> {
    #[inline]
    pub unsafe fn call_usize(__lhs: usize, __rhs: usize) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_const_i8_ptr_string {
    #[inline]
    pub unsafe fn call_i8_ptr_ref(__lhs: *const i8, __rhs: *const basic_string<i8>) -> i32 {
        let res = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_170a7(
            _CmpUnspecifiedParam { _empty: 0 },
            op_cmp_i8_char_traits_i8_allocator_i8(__rhs, __lhs),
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

impl __default_three_way_comparator_7e1f {
    #[inline]
    pub unsafe fn call_pair_i32_String16_ref(
        __lhs: *const pair<i32, String16>,
        __rhs: *const pair<i32, String16>,
    ) -> i32 {
        let res = op_cmp_i32_String16_i32_String16(__lhs, __rhs);
        if __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_0298f(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_49874(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_pair_isize_isize_1b46 {
    #[inline]
    pub unsafe fn call_pair_isize_isize_ref(__lhs: pair<isize, isize>, __rhs: pair<isize, isize>) -> i32 {
        let res = op_cmp_isize_isize_isize_isize(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_pair_usize_usize_c0c0 {
    #[inline]
    pub unsafe fn call_pair_usize_usize_ref(__lhs: pair<usize, usize>, __rhs: pair<usize, usize>) -> i32 {
        let res = op_cmp_usize_usize_usize_usize(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_363a {
    #[inline]
    pub unsafe fn call_pair_Node_ptr_usize_ref(__lhs: pair<*mut Node, usize>, __rhs: pair<*mut Node, usize>) -> i32 {
        let res = op_cmp_Node_ptr_usize_Node_ptr_usize(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_string_view_string_view {
    #[inline]
    pub unsafe fn call_string_view_ref_string_view_ref(
        __lhs: basic_string_view<i8, char_traits_i8>,
        __rhs: basic_string_view<i8, char_traits_i8>,
    ) -> i32 {
        let res = __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_958c5<tuple_SlotKind_i32_const_void_ptr, tuple_SlotKind_i32_const_void_ptr> {
    #[inline]
    pub unsafe fn call_tuple_SlotKind_i32_const_void_ptr_ref(
        __lhs: *const tuple_SlotKind_i32_const_void_ptr,
        __rhs: *const tuple_SlotKind_i32_const_void_ptr,
    ) -> i32 {
        let res = op_cmp_SlotKind_i32_3c1c(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_958c5<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32> {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        __lhs: *const tuple_ValueNode_ptr_i32,
        __rhs: *const tuple_ValueNode_ptr_i32,
    ) -> i32 {
        let res = op_cmp_ValueNode_ptr_3f89(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}
