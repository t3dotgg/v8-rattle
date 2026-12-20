// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__numeric/accumulate.h, third_party/libc++/src/include/__numeric/inner_product.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::vector::VectorIsizeAllocator;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::ArgsProductClosure;

#[inline]
pub unsafe fn accumulate(
    mut __first: __wrap_iter<*const f64>,
    __last: __wrap_iter<*const f64>,
    mut __init: f64,
) -> f64 {
    while !eq_wrap_iter_wrap_iter::<f64>(__first, __last) {
        __init = __init + *__first.deref();
        __wrap_iter::<*const f64>::inc(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn accumulate_isize(
    mut __first: __wrap_iter<*const VectorIsizeAllocator>,
    __last: __wrap_iter<*const VectorIsizeAllocator>,
    mut __init: usize,
    __binary_op: ArgsProductClosure,
) -> usize {
    while !eq_wrap_iter_wrap_iter::<VectorIsizeAllocator>(__first, __last) {
        __init = ArgsProductClosure::call(&raw const __binary_op, __init, __first.deref());
        __wrap_iter::<*const VectorIsizeAllocator>::inc(&raw mut __first);
    }
    __init
}

#[inline]
pub unsafe fn inner_product(
    mut __first1: __wrap_iter<*const f64>,
    __last1: __wrap_iter<*const f64>,
    mut __first2: __wrap_iter<*const f64>,
    mut __init: f64,
) -> f64 {
    while !eq_wrap_iter_wrap_iter::<f64>(__first1, __last1) {
        __init = __init + *__first1.deref() * *__first2.deref();
        __wrap_iter::<*const f64>::inc(&raw mut __first1);
        __wrap_iter::<*const f64>::inc(&raw mut __first2);
    }
    __init
}
