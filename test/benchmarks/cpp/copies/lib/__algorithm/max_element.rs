//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/max_element.h

use crate::lib::__algorithm::comp::__less;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_f64_ptr, op_eq___wrap_iter_f64_ptr_ref};

#[inline]
pub unsafe fn __max_element___less_ref___wrap_iter_f64_ptr(
    mut __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __comp: __less,
) -> __wrap_iter_f64_ptr {
    if !op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter_f64_ptr::op_inc(&raw mut i) as *const __wrap_iter_f64_ptr;
            op_eq___wrap_iter_f64_ptr_ref(*p_1, __last)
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
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __comp: __less,
) -> __wrap_iter_f64_ptr {
    __max_element___less_ref___wrap_iter_f64_ptr(__first, __last, __comp)
}

#[inline]
pub unsafe fn max_element___wrap_iter_f64_ptr(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
) -> __wrap_iter_f64_ptr {
    max_element___wrap_iter_f64_ptr___less(__first, __last, rt::zeroed!(__less))
}
