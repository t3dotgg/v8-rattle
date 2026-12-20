//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::experimental::redline::copies::lib::__utility::swap::swap_Variable;
use crate::experimental::redline::core_::builder::Variable;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::swap::swap;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

#[inline]
pub unsafe fn iter_swap_8699(__a: __wrap_iter<*mut Variable>, __b: __wrap_iter<*mut Variable>) {
    swap_Variable(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_vector_usize_ptr_b06f(
    __a: *mut vector_ElementOfImplCorpusType,
    __b: *mut vector_ElementOfImplCorpusType,
) {
    swap::<usize>(__a, __b);
}
