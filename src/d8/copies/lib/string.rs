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

use crate::imports::__libcpp_verbose_abort;
use crate::lib::string::{CharTraitsI8, basic_string};

impl basic_string<i8> {
    #[inline]
    pub unsafe fn find_last_of(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1859: libc++ Hardening assertion __s != nullptr failed: string::find_last_of(): received nullptr\n".as_ptr()));
        Self::find_last_of_s(this, __s, __pos, CharTraitsI8::length_2(__s))
    }
}
