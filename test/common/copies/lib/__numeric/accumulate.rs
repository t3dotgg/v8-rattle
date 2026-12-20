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

use crate::lib::__iterator::wrap_iter::{__wrap_iter_usize_ptr, op_eq};

#[inline]
pub unsafe fn accumulate___wrap_iter_usize_ptr_u64(
    mut __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    mut __init: u64,
) -> u64 {
    while !op_eq(__first, __last) {
        __init = __init.wrapping_add(*__first.__Cr_op_deref_const_74620() as u64);
        __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut __first);
    }
    __init
}
