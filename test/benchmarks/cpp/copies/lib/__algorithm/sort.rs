//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::min_element::__min_element___less_ref_58a3;

/// Ensures that __c(*__x, *__y) is true by swapping *__x and *__y if necessary.
#[inline]
pub unsafe fn __cond_swap___less_ref___wrap_iter_f64_ptr(
    __x: __wrap_iter<*mut f64>,
    __y: __wrap_iter<*mut f64>,
    __c: __Cr___less_9257e,
) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r = __c.call_f64_f64(*__x.op_deref(), *__y.op_deref());
    let tmp: f64 = if r { *__x.op_deref() } else { *__y.op_deref() };
    *__y.op_deref() = if r { *__y.op_deref() } else { *__x.op_deref() };
    *__x.op_deref() = tmp;
    !r
}

/// Ensures that *__x, *__y and *__z are ordered according to the comparator __c,
/// under the assumption that *__y and *__z are already ordered.
#[inline]
pub unsafe fn __partially_sorted_swap___less_ref___wrap_iter_f64_ptr(
    __x: __wrap_iter<*mut f64>,
    __y: __wrap_iter<*mut f64>,
    __z: __wrap_iter<*mut f64>,
    __c: *mut __Cr___less_9257e,
) -> bool {
    // Note: this function behaves correctly even with proxy iterators (because it relies on `value_type`).
    let r1 = (*__c).call_f64_f64(*__z.op_deref(), *__x.op_deref());
    let tmp: f64 = if r1 { *__z.op_deref() } else { *__x.op_deref() };
    *__z.op_deref() = if r1 { *__x.op_deref() } else { *__z.op_deref() };
    let r2 = (*__c).call_f64_f64(tmp, *__y.op_deref());
    *__x.op_deref() = if r2 { *__x.op_deref() } else { *__y.op_deref() };
    *__y.op_deref() = if r2 { *__y.op_deref() } else { tmp };
    !r1 || !r2
}

// stable, 2-3 compares, 0-2 swaps

#[inline]
pub unsafe fn __sort3_969b(
    __x1: __wrap_iter<*mut f64>,
    __x2: __wrap_iter<*mut f64>,
    __x3: __wrap_iter<*mut f64>,
    __c: *mut __Cr___less_9257e,
) -> bool {
    let swapped1 = __cond_swap___less_ref___wrap_iter_f64_ptr(__x2, __x3, *__c);
    let swapped2 = __partially_sorted_swap___less_ref___wrap_iter_f64_ptr(__x1, __x2, __x3, __c);
    swapped1 || swapped2
}

/// Assumes size > 0
#[inline]
pub unsafe fn __selection_sort_a602(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __comp: *mut __Cr___less_9257e,
) {
    let mut lm1 = __last;
    __wrap_iter::<*mut f64>::__Cr_op_dec_62b7f(&raw mut lm1);
    while !__Cr_op_eq_T_T_bc68b::<f64>(__first, lm1) {
        let i = __min_element___less_ref_58a3(__first, __last, *__comp);
        if !__Cr_op_eq_T_T_bc68b::<f64>(i, __first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<f64>(__first, i);
        }
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
    }
}
