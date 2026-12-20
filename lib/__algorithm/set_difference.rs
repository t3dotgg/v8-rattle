//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/set_difference.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::copy::__Cr___copy_T_T_T_122_e2ef9;
use crate::lib::__algorithm::in_out_result::__in_out_result_475a;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__vector::vector::vector_BigO;

#[inline]
pub unsafe fn __set_difference___less_cce6(
    __first1: *mut __wrap_iter<*mut u32>,
    __last1: *mut __wrap_iter<*mut u32>,
    __first2: *mut __wrap_iter<*mut u32>,
    __last2: *mut __wrap_iter<*mut u32>,
    __result: *mut back_insert_iterator<vector_BigO>,
    __comp: *mut __Cr___less_9257e,
) -> __in_out_result_475a {
    while !__Cr_op_eq_T_T_bc68b::<u32>(*__first1, *__last1) && !__Cr_op_eq_T_T_bc68b::<u32>(*__first2, *__last2) {
        if (*__comp).call_u32_u32(*(*__first1).op_deref(), *(*__first2).op_deref()) {
            back_insert_iterator::<vector_BigO>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<vector_BigO>::op_deref(__result),
                *(*__first1).op_deref(),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(__first1);
        } else if (*__comp).call_u32_u32(*(*__first2).op_deref(), *(*__first1).op_deref()) {
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(__first2);
        } else {
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(__first1);
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(__first2);
        }
    }
    __Cr___copy_T_T_T_122_e2ef9::<u32>(*__first1, *__last1, *__result)
}

#[inline]
pub unsafe fn set_difference_99f2(
    mut __first1: __wrap_iter<*mut u32>,
    mut __last1: __wrap_iter<*mut u32>,
    mut __first2: __wrap_iter<*mut u32>,
    mut __last2: __wrap_iter<*mut u32>,
    mut __result: back_insert_iterator<vector_BigO>,
) -> back_insert_iterator<vector_BigO> {
    __set_difference___less_cce6(
        &raw mut __first1,
        &raw mut __last1,
        &raw mut __first2,
        &raw mut __last2,
        &raw mut __result,
        &mut rt::zeroed!(__Cr___less_9257e),
    )
    .__out_
}
