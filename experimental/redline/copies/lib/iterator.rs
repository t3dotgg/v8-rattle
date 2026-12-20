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

use crate::lib::deque::{__deque_iterator, sub};
use crate::lib::string::string;

#[inline]
pub unsafe fn __distance(
    __first: __deque_iterator<string, *mut string, *mut *mut string>,
    __last: __deque_iterator<string, *mut string, *mut *mut string>,
) -> isize {
    sub::<string, 21>(__last, __first)
}
