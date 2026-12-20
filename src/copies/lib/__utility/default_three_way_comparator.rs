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
use crate::lib::__memory::shared_ptr::{op_cmp_NativeModule_NativeModule, shared_ptr_NativeModule};
use crate::lib::__utility::default_three_way_comparator::__default_three_way_comparator_i8_array_string;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::string::{op_cmp_i8_char_traits_i8_allocator_i8, op_cmp_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{__Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96, string_view};
use crate::src::copies::lib::__utility::pair::{
    op_cmp_Node_ptr_usize_Node_ptr_usize, op_cmp_i32_String16_i32_String16, op_cmp_isize_isize_isize_isize,
    op_cmp_usize_usize_usize_usize, pair_Node_ptr_usize, pair_i32_String16, pair_isize_isize,
};
use crate::src::copies::lib::tuple::{
    op_cmp_SlotKind_i32_3c1c, op_cmp_ValueNode_ptr_3f89, tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_u16_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_f64_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_isize_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_u8_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_usize_usize {
    pub _empty: u8,
}

impl __default_three_way_comparator_u16_u16 {
    #[inline]
    pub unsafe fn call(__lhs: u16, __rhs: u16) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_f64_f64 {
    #[inline]
    pub unsafe fn call(__lhs: f64, __rhs: f64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_i32_i32 {
    #[inline]
    pub unsafe fn call(__lhs: i32, __rhs: i32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_isize_isize {
    #[inline]
    pub unsafe fn call(__lhs: isize, __rhs: isize) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_u8_u8 {
    #[inline]
    pub unsafe fn call(__lhs: u8, __rhs: u8) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_u32_u32 {
    #[inline]
    pub unsafe fn call(__lhs: u32, __rhs: u32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_usize_usize {
    #[inline]
    pub unsafe fn call(__lhs: usize, __rhs: usize) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_const_i8_ptr_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_const_string_const_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_7e1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_pair_isize_isize_1b46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_pair_usize_usize_c0c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_363a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_b5e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_string_view_const_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_string_view_string_view {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_7439 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_5aae {
    pub _empty: u8,
}

impl __default_three_way_comparator_i8_array_string {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_bc7ec(__lhs: *const [i8; 3], __rhs: *const string) -> i32 {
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

impl __default_three_way_comparator_const_i8_ptr_string {
    #[inline]
    pub unsafe fn call(__lhs: *const i8, __rhs: *const string) -> i32 {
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

impl __default_three_way_comparator_const_string_const_string {
    #[inline]
    pub unsafe fn call(__lhs: *const string, __rhs: *const string) -> i32 {
        let res = op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__lhs, __rhs);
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
    pub unsafe fn call(__lhs: *const pair_i32_String16, __rhs: *const pair_i32_String16) -> i32 {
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
    pub unsafe fn call(__lhs: pair_isize_isize, __rhs: pair_isize_isize) -> i32 {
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
    pub unsafe fn call(__lhs: pair_usize_usize, __rhs: pair_usize_usize) -> i32 {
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
    pub unsafe fn call(__lhs: pair_Node_ptr_usize, __rhs: pair_Node_ptr_usize) -> i32 {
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

impl __default_three_way_comparator_b5e0 {
    #[inline]
    pub unsafe fn call(__lhs: shared_ptr_NativeModule, __rhs: shared_ptr_NativeModule) -> i32 {
        let res = op_cmp_NativeModule_NativeModule(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_string_view_const_string {
    #[inline]
    pub unsafe fn call(__lhs: string_view, __rhs: *const string) -> i32 {
        let res = __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96(__lhs, string::to_string_view(__rhs));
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
    pub unsafe fn call(__lhs: string_view, __rhs: string_view) -> i32 {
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

impl __default_three_way_comparator_7439 {
    #[inline]
    pub unsafe fn call(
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

impl __default_three_way_comparator_5aae {
    #[inline]
    pub unsafe fn call(__lhs: *const tuple_ValueNode_ptr_i32, __rhs: *const tuple_ValueNode_ptr_i32) -> i32 {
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
