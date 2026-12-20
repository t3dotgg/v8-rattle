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

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};

#[inline]
pub unsafe fn accumulate___wrap_iter_usize_ptr_u64(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    mut __init: u64,
) -> u64 {
    while !__Cr_op_eq_T_T_bc68b::<usize>(__first, __last) {
        __init = __init.wrapping_add(*__first.op_deref() as u64);
        __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __init
}
