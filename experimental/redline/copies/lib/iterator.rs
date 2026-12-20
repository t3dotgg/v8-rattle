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

use crate::lib::deque::{DequeIteratorString_2, sub};
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn __distance(__first: DequeIteratorString_2, __last: DequeIteratorString_2) -> isize {
    sub::<basic_string<i8>, 21>(__last, __first)
}
