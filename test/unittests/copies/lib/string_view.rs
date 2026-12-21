// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string_view

use crate::imports::__libcpp_verbose_abort;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::string::__str_rfind_i8;
use crate::test_::unittests::copies::lib::string::__str_find_last_of;
use rt::{Place as _, Ptr, Text as _};

impl string_view {
    /// rfind
    #[inline]
    pub unsafe fn rfind(self, __s: Self, __pos: usize) -> usize {
        __str_rfind_i8(self.data(), self.size(), __s.data(), __pos, __s.size())
    }

    #[inline]
    pub unsafe fn find_first_of(self, __c: i8, __pos: usize) -> usize { self.find_i8(__c, __pos) }

    #[inline]
    pub unsafe fn find_last_of_str(self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:612: libc++ Hardening assertion __s != nullptr failed: string_view::find_last_of(): received nullptr\n".as_ptr() as *mut i8));
        __str_find_last_of(self.data(), self.size(), __s, __pos, CharTraitsI8::length_2(__s))
    }
}
