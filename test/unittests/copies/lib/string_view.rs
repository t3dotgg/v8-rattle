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
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__string::char_traits::__str_rfind_i8_usize_bf41;
use crate::test_::unittests::copies::lib::__string::char_traits::__str_find_last_of_i8_usize_ac27;

impl string_view {
    // rfind
    #[inline]
    pub unsafe fn rfind_string_view(self, __s: Self, __pos: usize) -> usize {
        __str_rfind_i8_usize_bf41(
            self.__Cr_data_const_6cc5d(),
            self.__Cr_size_const_ed89c(),
            __s.__Cr_data_const_6cc5d(),
            __pos,
            __s.__Cr_size_const_ed89c(),
        )
    }

    #[inline]
    pub unsafe fn find_first_of(self, __c: i8, __pos: usize) -> usize { self.find(__c, __pos) }

    #[inline]
    pub unsafe fn find_last_of_i8_ptr(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:612: libc++ Hardening assertion __s != nullptr failed: string_view::find_last_of(): received nullptr\n".as_ptr()));
        __str_find_last_of_i8_usize_ac27(
            self.__Cr_data_const_6cc5d(),
            self.__Cr_size_const_ed89c(),
            __s,
            __pos,
            char_traits_i8::__Cr_length_i8_ptr_e0c70(__s),
        )
    }
}
