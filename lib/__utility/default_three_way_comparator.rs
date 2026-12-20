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
    __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_a4b81,
    __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6, strong_ordering,
};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair, pair_const_string_i32};
use crate::lib::string::{
    basic_string, op_cmp_i8_char_traits_i8_allocator_i8, op_cmp_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::{__Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96, basic_string_view};
#[cfg(feature = "shell")]
use crate::lib::__utility::pair::op_cmp;
#[cfg(feature = "shell")]
use crate::src::d8::d8::Worker;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::TorqueMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceId;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___default_three_way_comparator_51a15<_LHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_LHS>,
}

impl __Cr___default_three_way_comparator_51a15<u16> {
    #[inline]
    pub unsafe fn call_u16(__lhs: u16, __rhs: u16) -> i32 {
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
pub struct __Cr___default_three_way_comparator_958c5<_LHS, _RHS> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_LHS, _RHS)>,
}

pub type __Cr___default_three_way_comparator_i8_array_string_c9ffb =
    __Cr___default_three_way_comparator_958c5<[i8; 10], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_06025 =
    __Cr___default_three_way_comparator_958c5<[i8; 17], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_4683e =
    __Cr___default_three_way_comparator_958c5<[i8; 19], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_2acd1 =
    __Cr___default_three_way_comparator_958c5<[i8; 23], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_44c9e =
    __Cr___default_three_way_comparator_958c5<[i8; 3], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_15b43 =
    __Cr___default_three_way_comparator_958c5<[i8; 4], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_da422 =
    __Cr___default_three_way_comparator_958c5<[i8; 5], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_07c1f =
    __Cr___default_three_way_comparator_958c5<[i8; 6], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_77144 =
    __Cr___default_three_way_comparator_958c5<[i8; 7], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_425f7 =
    __Cr___default_three_way_comparator_958c5<[i8; 8], basic_string<i8>>;

pub type __Cr___default_three_way_comparator_i8_array_string_34079 =
    __Cr___default_three_way_comparator_958c5<[i8; 9], basic_string<i8>>;

pub type __default_three_way_comparator_const_i8_ptr_string =
    __Cr___default_three_way_comparator_958c5<*const i8, basic_string<i8>>;

pub type __default_three_way_comparator_const_string_const_string =
    __Cr___default_three_way_comparator_958c5<basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "v8")]
pub type __default_three_way_comparator_7e1f =
    __Cr___default_three_way_comparator_958c5<pair<i32, String16>, pair<i32, String16>>;

pub type __default_three_way_comparator_pair_isize_isize_1b46 =
    __Cr___default_three_way_comparator_958c5<pair<isize, isize>, pair<isize, isize>>;

pub type __default_three_way_comparator_pair_usize_usize_c0c0 =
    __Cr___default_three_way_comparator_958c5<pair<usize, usize>, pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type __default_three_way_comparator_363a =
    __Cr___default_three_way_comparator_958c5<pair<*mut Node, usize>, pair<*mut Node, usize>>;

#[cfg(feature = "torque_base")]
pub type __default_three_way_comparator_64ee =
    __Cr___default_three_way_comparator_958c5<pair<*mut TorqueMacro, SourceId>, pair<*mut TorqueMacro, SourceId>>;

#[cfg(feature = "shell")]
pub type __default_three_way_comparator_763b =
    __Cr___default_three_way_comparator_958c5<shared_ptr<Worker>, shared_ptr<Worker>>;

#[cfg(feature = "v8")]
pub type __default_three_way_comparator_b5e0 =
    __Cr___default_three_way_comparator_958c5<shared_ptr<NativeModule>, shared_ptr<NativeModule>>;

pub type __default_three_way_comparator_string_view_const_string =
    __Cr___default_three_way_comparator_958c5<basic_string_view<i8, char_traits_i8>, basic_string<i8>>;

pub type __default_three_way_comparator_string_view_string_view = __Cr___default_three_way_comparator_958c5<
    basic_string_view<i8, char_traits_i8>,
    basic_string_view<i8, char_traits_i8>,
>;

impl<const N: usize> __Cr___default_three_way_comparator_958c5<[i8; N], basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_52afd(
        __lhs: *const [i8; N],
        __rhs: *const basic_string<i8>,
    ) -> i32 {
        let res: strong_ordering = __Cr_op_cmp__CmpUnspecifiedParam_strong_ordering_319bc(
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

    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_53377(
        __lhs: *const [i8; N],
        __rhs: *const basic_string<i8>,
    ) -> i32 {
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

impl __default_three_way_comparator_const_string_const_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_47ff1(
        __lhs: *const basic_string<i8>,
        __rhs: *const basic_string<i8>,
    ) -> i32 {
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

impl __Cr___default_three_way_comparator_958c5<pair_const_string_i32, pair_const_string_i32> {
    #[cfg(feature = "shell")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_8290f(__lhs: *const pair_const_string_i32, __rhs: *const pair_const_string_i32) -> i32 {
        let res = op_cmp(__lhs, __rhs);
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(res, _CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl<T: Copy> __Cr___default_three_way_comparator_958c5<shared_ptr<T>, shared_ptr<T>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_call_T_T_1e5b7(__lhs: shared_ptr<T>, __rhs: shared_ptr<T>) -> i32 {
        let res = crate::lib::__memory::shared_ptr::op_cmp::<T>(__lhs, __rhs);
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
    pub unsafe fn call_string_view_ref_string_ref(
        __lhs: basic_string_view<i8, char_traits_i8>,
        __rhs: *const basic_string<i8>,
    ) -> i32 {
        let res = __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96(
            __lhs,
            <basic_string<i8>>::to_string_view(__rhs),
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
