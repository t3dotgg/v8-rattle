//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/max_element.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};

#[inline]
pub unsafe fn __max_element___less_ref___wrap_iter_f64_ptr(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: __Cr___less_9257e,
) -> __wrap_iter<*mut f64> {
    if !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
            __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
        } {
            if __comp.call_f64_f64(*__first.op_deref(), *i.op_deref()) {
                __first = i;
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn max_element___wrap_iter_f64_ptr___less(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: __Cr___less_9257e,
) -> __wrap_iter<*mut f64> {
    __max_element___less_ref___wrap_iter_f64_ptr(__first, __last, __comp)
}

#[inline]
pub unsafe fn max_element___wrap_iter_f64_ptr(
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
) -> __wrap_iter<*mut f64> {
    max_element___wrap_iter_f64_ptr___less(__first, __last, rt::zeroed!(__Cr___less_9257e))
}
