// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::lib::iterator::__wrap_iter;
use crate::lib::string::basic_string;

impl basic_string<i8> {
    #[inline]
    pub unsafe fn cend(this: *const Self) -> __wrap_iter<*const i8> { Self::end_const(this) }
}
