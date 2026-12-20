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

use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_f64_ptr, op_eq___wrap_iter_const_f64_ptr_ref};
use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_vector_isize_ptr, op_eq___wrap_iter_const_vector_isize_ptr_ref,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::Benchmark_ArgsProduct_Lambda;

#[inline]
pub unsafe fn accumulate___wrap_iter_const_f64_ptr_f64(
    mut __first: __wrap_iter_const_f64_ptr,
    __last: __wrap_iter_const_f64_ptr,
    mut __init: f64,
) -> f64 {
    while !op_eq___wrap_iter_const_f64_ptr_ref(__first, __last) {
        __init = __init + *__first.op_deref();
        __wrap_iter_const_f64_ptr::op_inc(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_ba3d(
    mut __first: __wrap_iter_const_vector_isize_ptr,
    __last: __wrap_iter_const_vector_isize_ptr,
    mut __init: usize,
    __binary_op: Benchmark_ArgsProduct_Lambda,
) -> usize {
    while !op_eq___wrap_iter_const_vector_isize_ptr_ref(__first, __last) {
        __init = Benchmark_ArgsProduct_Lambda::call(&raw const __binary_op, __init, __first.op_deref());
        __wrap_iter_const_vector_isize_ptr::op_inc(&raw mut __first);
    }
    __init
}
