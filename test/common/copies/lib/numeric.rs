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

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};

#[inline]
pub unsafe fn accumulate(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    mut __init: u64,
) -> u64 {
    while !eq_wrap_iter::<usize>(__first, __last) {
        __init = __init.wrapping_add(*__first.deref() as u64);
        __wrap_iter::<*mut usize>::inc_2(&raw mut __first);
    }
    __init
}
