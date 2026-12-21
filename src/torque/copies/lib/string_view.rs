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
use crate::lib::string::{CharTraitsI8, __str_find_with_n_i8, __str_rfind_with_n_i8};
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

impl string_view {
    #[inline]
    pub unsafe fn find_str(self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:535: libc++ Hardening assertion __s != nullptr failed: string_view::find(): received nullptr\n".as_ptr() as *mut i8));
        __str_find_with_n_i8(self.data(), self.size(), __s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn rfind_str(self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:560: libc++ Hardening assertion __s != nullptr failed: string_view::rfind(): received nullptr\n".as_ptr() as *mut i8));
        __str_rfind_with_n_i8(self.data(), self.size(), __s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn starts_with_str(self, __s: Ptr<i8>) -> bool { self.starts_with(Self::from_value_i8(__s)) }
}

// [string.view.comparison]

/// The dummy default template parameters are used to work around a MSVC issue with mangling, see VSO-409326 for details.
/// This applies to the other sufficient overloads below for the other comparison operators.
#[inline]
pub unsafe fn eq(__lhs: string_view, __rhs: string_view) -> bool {
    if __lhs.size() != __rhs.size() {
        return false;
    }
    __lhs.compare_i8(__rhs) == 0
}
