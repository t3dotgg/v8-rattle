//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/min_element.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__functional::identity::__identity;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_f64_ptr, op_eq___wrap_iter_f64_ptr_ref};
use crate::src::copies::lib::__type_traits::invoke::__invoke___identity_ref_f64_ref;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke___less_ref_f64_ref_f64_ref;

#[inline]
pub unsafe fn __min_element___less_ref_541d(
    mut __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __comp: __less,
    __proj: __identity,
) -> __wrap_iter_f64_ptr {
    if op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_f64_ptr::op_inc(&raw mut i) as *const __wrap_iter_f64_ptr;
        op_eq___wrap_iter_f64_ptr_ref(*p_1, __last)
    } {
        if __invoke___less_ref_f64_ref_f64_ref(
            __comp,
            *__invoke___identity_ref_f64_ref(__proj, i.op_deref()),
            *__invoke___identity_ref_f64_ref(__proj, __first.op_deref()),
        ) {
            __first = i;
        }
    }
    __first
}

#[inline]
pub unsafe fn __min_element___less_ref_58a3(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __comp: __less,
) -> __wrap_iter_f64_ptr {
    let proj: __identity = rt::zeroed!(__identity);
    __min_element___less_ref_541d(__first, __last, __comp, proj)
}
