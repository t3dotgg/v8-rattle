//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/binary_search.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::lower_bound::{
    lower_bound_64e7, lower_bound___less_ref, lower_bound_c721, lower_bound_const_i32_ptr_i32___less_ref,
    lower_bound_d3ff,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;

#[inline]
pub unsafe fn binary_search_const_i32_ptr_i32___less(
    mut __first: *const i32,
    __last: *const i32,
    __value: *const i32,
    mut __comp: __Cr___less_9257e,
) -> bool {
    __first = lower_bound_const_i32_ptr_i32___less_ref(__first, __last, __value, &raw mut __comp);
    __first != __last && !__comp.__Cr_call_T_T_const_42_33d6d(*__value, *__first)
}

#[inline]
pub unsafe fn binary_search_2a20(
    mut __first: *const TrappingInstructionData,
    __last: *const TrappingInstructionData,
    __value: *const TrappingInstructionData,
    mut __comp: Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
) -> bool {
    __first = lower_bound_d3ff(__first, __last, __value, &raw mut __comp);
    __first != __last && !rt::known(__comp)(__value, __first)
}

#[inline]
pub unsafe fn binary_search___less<T: Copy>(
    mut __first: *mut *mut T,
    __last: *mut *mut T,
    __value: *const *mut T,
    mut __comp: __Cr___less_9257e,
) -> bool {
    __first = lower_bound___less_ref::<T>(__first, __last, __value, &raw mut __comp);
    __first != __last && !__comp.__Cr_call_T_T_const_42_b2825::<T>(*__value, *__first)
}

#[inline]
pub unsafe fn binary_search_0ac4(
    mut __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __value: *const i32,
    mut __comp: __Cr___less_9257e,
) -> bool {
    __first = lower_bound_64e7(__first, __last, __value, &raw mut __comp);
    !__Cr_op_eq_T_T_1f82b::<i32>(__first, __last) && !__comp.__Cr_call_T_T_const_42_33d6d(*__value, *__first.op_deref())
}

#[inline]
pub unsafe fn binary_search___wrap_iter_i32_ptr_i32___less(
    mut __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
    mut __comp: __Cr___less_9257e,
) -> bool {
    __first = lower_bound_c721(__first, __last, __value, &raw mut __comp);
    !__Cr_op_eq_T_T_bc68b::<i32>(__first, __last) && !__comp.__Cr_call_T_T_const_42_33d6d(*__value, *__first.op_deref())
}

#[inline]
pub unsafe fn binary_search_const_i32_ptr_i32(__first: *const i32, __last: *const i32, __value: *const i32) -> bool {
    binary_search_const_i32_ptr_i32___less(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn binary_search<T: Copy>(__first: *mut *mut T, __last: *mut *mut T, __value: *const *mut T) -> bool {
    binary_search___less::<T>(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn binary_search___wrap_iter_const_i32_ptr_i32(
    __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __value: *const i32,
) -> bool {
    binary_search_0ac4(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}

#[inline]
pub unsafe fn binary_search___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
) -> bool {
    binary_search___wrap_iter_i32_ptr_i32___less(__first, __last, __value, rt::zeroed!(__Cr___less_9257e))
}
