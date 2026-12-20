//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/binary_search.h

use crate::lib::__algorithm::comp::__less;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::copies::lib::__algorithm::lower_bound::{
    lower_bound_64e7, lower_bound_a101, lower_bound_c721, lower_bound_const_i32_ptr_i32___less_ref, lower_bound_d3ff,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i32_ptr, __wrap_iter_i32_ptr, op_eq___wrap_iter_const_i32_ptr_ref, op_eq___wrap_iter_i32_ptr_ref,
};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;

#[inline]
pub unsafe fn binary_search_const_i32_ptr_i32___less(
    mut __first: *const i32,
    __last: *const i32,
    __value: *const i32,
    mut __comp: __less,
) -> bool {
    __first = lower_bound_const_i32_ptr_i32___less_ref(__first, __last, __value, &raw mut __comp);
    __first != __last && !__comp.call_i32_i32(*__value, *__first)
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
pub unsafe fn binary_search_0ac4(
    mut __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __value: *const i32,
    mut __comp: __less,
) -> bool {
    __first = lower_bound_64e7(__first, __last, __value, &raw mut __comp);
    !op_eq___wrap_iter_const_i32_ptr_ref(__first, __last) && !__comp.call_i32_i32(*__value, *__first.op_deref())
}

#[inline]
pub unsafe fn binary_search___wrap_iter_i32_ptr_i32___less(
    mut __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
    mut __comp: __less,
) -> bool {
    __first = lower_bound_c721(__first, __last, __value, &raw mut __comp);
    !op_eq___wrap_iter_i32_ptr_ref(__first, __last) && !__comp.call_i32_i32(*__value, *__first.op_deref())
}

#[inline]
pub unsafe fn binary_search_5633(
    mut __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *mut ObjectData,
    mut __comp: __less,
) -> bool {
    __first = lower_bound_a101(__first, __last, __value, &raw mut __comp);
    __first != __last && !__comp.call_ObjectData_ptr_ObjectData_ptr(*__value, *__first)
}

#[inline]
pub unsafe fn binary_search_const_i32_ptr_i32(__first: *const i32, __last: *const i32, __value: *const i32) -> bool {
    binary_search_const_i32_ptr_i32___less(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn binary_search___wrap_iter_const_i32_ptr_i32(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __value: *const i32,
) -> bool {
    binary_search_0ac4(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn binary_search___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
) -> bool {
    binary_search___wrap_iter_i32_ptr_i32___less(__first, __last, __value, rt::zeroed!(__less))
}

#[inline]
pub unsafe fn binary_search_6eef(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __value: *const *mut ObjectData,
) -> bool {
    binary_search_5633(__first, __last, __value, rt::zeroed!(__less))
}
