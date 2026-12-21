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

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn accumulate(__first: __wrap_iter<Ptr<f64>>, __last: __wrap_iter<Ptr<f64>>, mut __init: f64) -> f64 {
    while !eq_wrap_iter(__first, __last) {
        __init = __init + *__first.deref();
        __first.inc();
    }
    __init
}

#[inline]
pub unsafe fn accumulate_isize(
    __first: __wrap_iter<Ptr<vector<isize, allocator<isize>>>>,
    __last: __wrap_iter<Ptr<vector<isize, allocator<isize>>>>,
    mut __init: usize,
    __binary_op: impl Fn(usize, Ptr<vector<isize, allocator<isize>>>) -> usize + Copy,
) -> usize {
    while !eq_wrap_iter(__first, __last) {
        __init = __binary_op(__init, __first.deref());
        __first.inc();
    }
    __init
}

#[inline]
pub unsafe fn inner_product(
    __first1: __wrap_iter<Ptr<f64>>,
    __last1: __wrap_iter<Ptr<f64>>,
    __first2: __wrap_iter<Ptr<f64>>,
    mut __init: f64,
) -> f64 {
    while !eq_wrap_iter(__first1, __last1) {
        __init = __init + *__first1.deref() * *__first2.deref();
        __first1.inc();
        __first2.inc();
    }
    __init
}
