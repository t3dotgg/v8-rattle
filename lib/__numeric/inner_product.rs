// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__numeric/inner_product.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};

#[inline]
pub unsafe fn inner_product_22e3(
    mut __first1: __wrap_iter<*const f64>,
    __last1: __wrap_iter<*const f64>,
    mut __first2: __wrap_iter<*const f64>,
    mut __init: f64,
) -> f64 {
    while !__Cr_op_eq_T_T_1f82b::<f64>(__first1, __last1) {
        __init = __init + *__first1.op_deref() * *__first2.op_deref();
        __wrap_iter::<*const f64>::__Cr_op_inc_9f5ff(&raw mut __first1);
        __wrap_iter::<*const f64>::__Cr_op_inc_9f5ff(&raw mut __first2);
    }
    __init
}
