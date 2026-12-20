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

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::op_sub_45a0;

#[inline]
pub unsafe fn __distance_fa2e(
    __first: reverse_iterator<__wrap_iter<*mut string>>,
    __last: reverse_iterator<__wrap_iter<*mut string>>,
) -> isize {
    op_sub_45a0(__last, __first)
}

#[inline]
pub unsafe fn distance_ab68(
    __first: reverse_iterator<__wrap_iter<*mut string>>,
    __last: reverse_iterator<__wrap_iter<*mut string>>,
) -> isize {
    __distance_fa2e(__first, __last)
}
