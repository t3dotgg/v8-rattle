//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/set_difference.h

use crate::experimental::redline::copies::lib::__algorithm::copy::__copy_017a;
use crate::experimental::redline::copies::lib::__algorithm::in_out_result::__in_out_result_475a;
use crate::lib::__algorithm::comp::__less;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};

#[inline]
pub unsafe fn __set_difference___less_cce6(
    __first1: *mut __wrap_iter_u32_ptr,
    __last1: *mut __wrap_iter_u32_ptr,
    __first2: *mut __wrap_iter_u32_ptr,
    __last2: *mut __wrap_iter_u32_ptr,
    __result: *mut back_insert_iterator_vector_u32,
    __comp: *mut __less,
) -> __in_out_result_475a {
    while !op_eq___wrap_iter_u32_ptr_ref(*__first1, *__last1) && !op_eq___wrap_iter_u32_ptr_ref(*__first2, *__last2) {
        if (*__comp).call_u32_u32(*(*__first1).op_deref(), *(*__first2).op_deref()) {
            back_insert_iterator_vector_u32::op_assign(
                back_insert_iterator_vector_u32::op_deref(__result),
                (*__first1).op_deref(),
            );
            __wrap_iter_u32_ptr::op_inc(__first1);
        } else if (*__comp).call_u32_u32(*(*__first2).op_deref(), *(*__first1).op_deref()) {
            __wrap_iter_u32_ptr::op_inc(__first2);
        } else {
            __wrap_iter_u32_ptr::op_inc(__first1);
            __wrap_iter_u32_ptr::op_inc(__first2);
        }
    }
    __copy_017a(*__first1, *__last1, *__result)
}

#[inline]
pub unsafe fn set_difference_99f2(
    mut __first1: __wrap_iter_u32_ptr,
    mut __last1: __wrap_iter_u32_ptr,
    mut __first2: __wrap_iter_u32_ptr,
    mut __last2: __wrap_iter_u32_ptr,
    mut __result: back_insert_iterator_vector_u32,
) -> back_insert_iterator_vector_u32 {
    __set_difference___less_cce6(
        &raw mut __first1,
        &raw mut __last1,
        &raw mut __first2,
        &raw mut __last2,
        &raw mut __result,
        &mut rt::zeroed!(__less),
    )
    .__out_
}
