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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__string::char_traits::{__str_find_i8_usize_dccf, __str_rfind_i8_usize_d1f7, char_traits_i8};
use crate::lib::string_view::basic_string_view;

impl basic_string_view<i8, char_traits_i8> {
    #[inline]
    pub unsafe fn __Cr_find_i8_ptr_usize_const_b9ed5(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:535: libc++ Hardening assertion __s != nullptr failed: string_view::find(): received nullptr\n".as_ptr()));
        __str_find_i8_usize_dccf(self.data(), self.size(), __s, __pos, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

    #[inline]
    pub unsafe fn __Cr_rfind_i8_ptr_usize_const_d608f(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:560: libc++ Hardening assertion __s != nullptr failed: string_view::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i8_usize_d1f7(self.data(), self.size(), __s, __pos, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

    #[inline]
    pub unsafe fn __Cr_starts_with_i8_ptr_const_2fdc0(self, __s: *const i8) -> bool {
        self.__Cr_starts_with_string_view_const_2b1d5(Self::__Cr_new_i8_ptr_5b92d(__s))
    }
}

// [string.view.comparison]

/// The dummy default template parameters are used to work around a MSVC issue with mangling, see VSO-409326 for details.
/// This applies to the other sufficient overloads below for the other comparison operators.
#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_1(
    __lhs: basic_string_view<i8, char_traits_i8>,
    __rhs: basic_string_view<i8, char_traits_i8>,
) -> bool {
    if __lhs.size() != __rhs.size() {
        return false;
    }
    __lhs.__Cr_compare_string_view_const_96d59(__rhs) == 0
}
