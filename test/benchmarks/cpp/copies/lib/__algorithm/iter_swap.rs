//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::lib::__utility::swap::swap_usize;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_f64_ptr, __wrap_iter_isize_ptr};
use crate::src::copies::lib::__utility::swap::{swap_f64, swap_isize};

#[inline]
pub unsafe fn iter_swap_3be1(__a: __wrap_iter_f64_ptr, __b: __wrap_iter_f64_ptr) {
    swap_f64(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_12e4(__a: __wrap_iter_isize_ptr, __b: __wrap_iter_isize_ptr) {
    swap_isize(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_5173(__a: __wrap_iter_usize_ptr, __b: __wrap_iter_usize_ptr) {
    swap_usize(__a.__Cr_op_deref_const_74620(), __b.__Cr_op_deref_const_74620());
}
