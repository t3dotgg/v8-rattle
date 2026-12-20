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

use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_f64_ptr, op_eq___wrap_iter_const_f64_ptr_ref};

#[inline]
pub unsafe fn inner_product_22e3(
    mut __first1: __wrap_iter_const_f64_ptr,
    __last1: __wrap_iter_const_f64_ptr,
    mut __first2: __wrap_iter_const_f64_ptr,
    mut __init: f64,
) -> f64 {
    while !op_eq___wrap_iter_const_f64_ptr_ref(__first1, __last1) {
        __init = __init + *__first1.op_deref() * *__first2.op_deref();
        __wrap_iter_const_f64_ptr::op_inc(&raw mut __first1);
        __wrap_iter_const_f64_ptr::op_inc(&raw mut __first2);
    }
    __init
}
