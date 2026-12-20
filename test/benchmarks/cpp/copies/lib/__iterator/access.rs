// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::__wrap_iter_const_vector_isize_ptr;
use crate::test_::benchmarks::cpp::copies::lib::__vector::vector::vector_vector_isize;

#[inline]
pub unsafe fn begin_vector_vector_isize(__c: *const vector_vector_isize) -> __wrap_iter_const_vector_isize_ptr {
    vector_vector_isize::begin_const(__c)
}

#[inline]
pub unsafe fn end_vector_vector_isize(__c: *const vector_vector_isize) -> __wrap_iter_const_vector_isize_ptr {
    vector_vector_isize::end_const(__c)
}
