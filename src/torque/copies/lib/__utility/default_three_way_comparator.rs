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
    _CmpUnspecifiedParam, __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc,
    __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81, __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_e599c,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6, __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_f3339,
};
use crate::lib::__utility::default_three_way_comparator::{
    __default_three_way_comparator_i8_array_string, __default_three_way_comparator_string_string,
};
use crate::lib::string::{op_cmp_i8_char_traits_i8_allocator_i8, op_cmp_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::torque::copies::lib::__utility::pair::{op_cmp_TorqueMacro_ptr_8c0f, pair_TorqueMacro_ptr_SourceId};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_c9ffb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_15b43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_da422 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_77144 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_64ee {
    pub _empty: u8,
}

impl __Cr___default_three_way_comparator_i8_array_string_c9ffb {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 10], __rhs: *const string) -> i32 {
        let res = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc(
            _CmpUnspecifiedParam { _empty: 0 },
            op_cmp_i8_char_traits_i8_allocator_i8(__rhs, __lhs as *const i8),
        );
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_i8_array_string {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_ca4ec(__lhs: *const [i8; 3], __rhs: *const string) -> i32 {
        let res = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc(
            _CmpUnspecifiedParam { _empty: 0 },
            op_cmp_i8_char_traits_i8_allocator_i8(__rhs, __lhs as *const i8),
        );
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_i8_array_string_15b43 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_e6a00(__lhs: *const [i8; 4], __rhs: *const string) -> i32 {
        let res = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc(
            _CmpUnspecifiedParam { _empty: 0 },
            op_cmp_i8_char_traits_i8_allocator_i8(__rhs, __lhs as *const i8),
        );
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_i8_array_string_da422 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_17a81(__lhs: *const [i8; 5], __rhs: *const string) -> i32 {
        let res = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc(
            _CmpUnspecifiedParam { _empty: 0 },
            op_cmp_i8_char_traits_i8_allocator_i8(__rhs, __lhs as *const i8),
        );
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __Cr___default_three_way_comparator_i8_array_string_77144 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_9379b(__lhs: *const [i8; 7], __rhs: *const string) -> i32 {
        let res = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc(
            _CmpUnspecifiedParam { _empty: 0 },
            op_cmp_i8_char_traits_i8_allocator_i8(__rhs, __lhs as *const i8),
        );
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_64ee {
    #[inline]
    pub unsafe fn call(__lhs: pair_TorqueMacro_ptr_SourceId, __rhs: pair_TorqueMacro_ptr_SourceId) -> i32 {
        let res = op_cmp_TorqueMacro_ptr_8c0f(__lhs, __rhs);
        if __Cr_op_lt_weak_ordering__CmpUnspecifiedParam_f3339(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_weak_ordering__CmpUnspecifiedParam_e599c(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_string_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_ee37c(__lhs: *const string, __rhs: *const string) -> i32 {
        let res = op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}
