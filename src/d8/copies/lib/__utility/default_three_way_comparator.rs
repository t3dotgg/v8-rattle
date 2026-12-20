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
use crate::src::d8::copies::lib::__memory::shared_ptr::{op_cmp_Worker_Worker, shared_ptr_Worker};
use crate::src::d8::copies::lib::__utility::pair::{
    op_cmp_string_a628, op_cmp_string_e251, pair_string_ModuleType, pair_string_ScriptType,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_dbb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_8d86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_763b {
    pub _empty: u8,
}

impl __default_three_way_comparator_dbb8 {
    #[inline]
    pub unsafe fn call(__lhs: *const pair_string_ModuleType, __rhs: *const pair_string_ModuleType) -> i32 {
        let res = op_cmp_string_a628(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_8d86 {
    #[inline]
    pub unsafe fn call(__lhs: *const pair_string_ScriptType, __rhs: *const pair_string_ScriptType) -> i32 {
        let res = op_cmp_string_e251(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_763b {
    #[inline]
    pub unsafe fn call(__lhs: shared_ptr_Worker, __rhs: shared_ptr_Worker) -> i32 {
        let res = op_cmp_Worker_Worker(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}
