// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;

impl __wrap_iter<*const i8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null::<i8>() } }
}
