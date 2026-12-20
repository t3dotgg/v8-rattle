// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__numeric/accumulate.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__vector::vector::vector_isize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::Benchmark_ArgsProduct_Lambda;

#[inline]
pub unsafe fn accumulate___wrap_iter_const_f64_ptr_f64(
    mut __first: __wrap_iter<*const f64>,
    __last: __wrap_iter<*const f64>,
    mut __init: f64,
) -> f64 {
    while !__Cr_op_eq_T_T_1f82b::<f64>(__first, __last) {
        __init = __init + *__first.op_deref();
        __wrap_iter::<*const f64>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_ba3d(
    mut __first: __wrap_iter<*const vector_isize>,
    __last: __wrap_iter<*const vector_isize>,
    mut __init: usize,
    __binary_op: Benchmark_ArgsProduct_Lambda,
) -> usize {
    while !__Cr_op_eq_T_T_1f82b::<vector_isize>(__first, __last) {
        __init = Benchmark_ArgsProduct_Lambda::call(&raw const __binary_op, __init, __first.op_deref());
        __wrap_iter::<*const vector_isize>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __init
}
