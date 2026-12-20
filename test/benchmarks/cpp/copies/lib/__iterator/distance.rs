// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::test_::benchmarks::cpp::copies::lib::__iterator::wrap_iter::{__wrap_iter_Run_ptr, op_sub_Run_ptr};

#[inline]
pub unsafe fn __distance___wrap_iter_Run_ptr_0(__first: __wrap_iter_Run_ptr, __last: __wrap_iter_Run_ptr) -> isize {
    op_sub_Run_ptr(__last, __first)
}

#[inline]
pub unsafe fn distance___wrap_iter_Run_ptr(__first: __wrap_iter_Run_ptr, __last: __wrap_iter_Run_ptr) -> isize {
    __distance___wrap_iter_Run_ptr_0(__first, __last)
}
