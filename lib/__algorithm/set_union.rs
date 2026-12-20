//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/set_union.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::copy::__Cr___copy_T_T_T_122_e2ef9;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__vector::vector::vector_BigO;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_union_result_f43d {
    pub __in1_: __wrap_iter<*mut u32>,
    pub __in2_: __wrap_iter<*mut u32>,
    pub __out_: back_insert_iterator<vector_BigO>,
}

impl __set_union_result_f43d {
    /// need a constructor as C++03 aggregate init is hard
    #[inline]
    pub unsafe fn new(
        __in_iter1: __wrap_iter<*mut u32>,
        __in_iter2: __wrap_iter<*mut u32>,
        __out_iter: back_insert_iterator<vector_BigO>,
    ) -> Self {
        Self { __in1_: __in_iter1, __in2_: __in_iter2, __out_: __out_iter }
    }
}

#[inline]
pub unsafe fn __set_union___less_ref_ee16(
    mut __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    mut __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    mut __result: back_insert_iterator<vector_BigO>,
    __comp: *mut __Cr___less_9257e,
) -> __set_union_result_f43d {
    while !__Cr_op_eq_T_T_bc68b::<u32>(__first1, __last1) {
        if __Cr_op_eq_T_T_bc68b::<u32>(__first2, __last2) {
            let ret1 = __Cr___copy_T_T_T_122_e2ef9::<u32>(__first1, __last1, __result);
            return __set_union_result_f43d::new(ret1.__in_, __first2, ret1.__out_);
        }
        if (*__comp).call_u32_u32(*__first2.op_deref(), *__first1.op_deref()) {
            back_insert_iterator::<vector_BigO>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<vector_BigO>::op_deref(&raw mut __result),
                *__first2.op_deref(),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            if !(*__comp).call_u32_u32(*__first1.op_deref(), *__first2.op_deref()) {
                __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first2);
            }
            back_insert_iterator::<vector_BigO>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<vector_BigO>::op_deref(&raw mut __result),
                *__first1.op_deref(),
            );
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first1);
        }
    }
    let ret2 = __Cr___copy_T_T_T_122_e2ef9::<u32>(__first2, __last2, __result);
    __set_union_result_f43d::new(__first1, ret2.__in_, ret2.__out_)
}

#[inline]
pub unsafe fn set_union_416d(
    __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    __result: back_insert_iterator<vector_BigO>,
    mut __comp: __Cr___less_9257e,
) -> back_insert_iterator<vector_BigO> {
    __set_union___less_ref_ee16(__first1, __last1, __first2, __last2, __result, &raw mut __comp).__out_
}

#[inline]
pub unsafe fn set_union_fc96(
    __first1: __wrap_iter<*mut u32>,
    __last1: __wrap_iter<*mut u32>,
    __first2: __wrap_iter<*mut u32>,
    __last2: __wrap_iter<*mut u32>,
    __result: back_insert_iterator<vector_BigO>,
) -> back_insert_iterator<vector_BigO> {
    set_union_416d(__first1, __last1, __first2, __last2, __result, rt::zeroed!(__Cr___less_9257e))
}
