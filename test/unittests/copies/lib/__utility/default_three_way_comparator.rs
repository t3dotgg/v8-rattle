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
use crate::src::torque::copies::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_i8_array_string_15b43,
    __Cr___default_three_way_comparator_i8_array_string_77144,
    __Cr___default_three_way_comparator_i8_array_string_da422,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_f32_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_i64_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_i16_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_i8_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_u64_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __default_three_way_comparator_u16_u16 {
    pub _empty: u8,
}

impl __default_three_way_comparator_f32_f32 {
    #[inline]
    pub unsafe fn call(__lhs: f32, __rhs: f32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_i64_i64 {
    #[inline]
    pub unsafe fn call(__lhs: i64, __rhs: i64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_i16_i16 {
    #[inline]
    pub unsafe fn call(__lhs: i16, __rhs: i16) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_i8_i8 {
    #[inline]
    pub unsafe fn call(__lhs: i8, __rhs: i8) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_u64_u64 {
    #[inline]
    pub unsafe fn call(__lhs: u64, __rhs: u64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_4683e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_2acd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_07c1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_425f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_i8_array_string_34079 {
    pub _empty: u8,
}

impl __Cr___default_three_way_comparator_i8_array_string_4683e {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 19], __rhs: *const string) -> i32 {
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

impl __Cr___default_three_way_comparator_i8_array_string_2acd1 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 23], __rhs: *const string) -> i32 {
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

impl __Cr___default_three_way_comparator_i8_array_string_15b43 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_c78a9(__lhs: *const [i8; 4], __rhs: *const string) -> i32 {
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

impl __Cr___default_three_way_comparator_i8_array_string_da422 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_e4c2e(__lhs: *const [i8; 5], __rhs: *const string) -> i32 {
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

impl __Cr___default_three_way_comparator_i8_array_string_07c1f {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 6], __rhs: *const string) -> i32 {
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

impl __Cr___default_three_way_comparator_i8_array_string_77144 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_2b1b5(__lhs: *const [i8; 7], __rhs: *const string) -> i32 {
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

impl __Cr___default_three_way_comparator_i8_array_string_425f7 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 8], __rhs: *const string) -> i32 {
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

impl __Cr___default_three_way_comparator_i8_array_string_34079 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 9], __rhs: *const string) -> i32 {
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
