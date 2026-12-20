// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::lib::span::span_i8;

impl span_i8 {
    #[inline]
    pub unsafe fn new_27(__arr: *mut [i8; 27]) -> Self { Self { __data_: __arr as *mut i8, __size_: 27 } }
}
