//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/min_element.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke___less_ref_f64_ref_f64_ref;

#[inline]
pub unsafe fn __min_element___less_ref_541d(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: __Cr___less_9257e,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    if __Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
        __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
    } {
        if __invoke___less_ref_f64_ref_f64_ref(
            __comp,
            *__invoke___identity_ref::<*mut f64>(__proj, i.op_deref()),
            *__invoke___identity_ref::<*mut f64>(__proj, __first.op_deref()),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element___less_ref_58a3(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: __Cr___less_9257e,
) -> __wrap_iter<*mut f64> {
    let proj: __identity = rt::zeroed!(__identity);
    __min_element___less_ref_541d(__first, __last, __comp, proj)
}
