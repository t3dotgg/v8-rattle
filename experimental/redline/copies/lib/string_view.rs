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

use crate::experimental::redline::copies::lib::__string::char_traits::{
    __do_string_hash_const_i8_ptr, __str_find_first_not_of_i8_usize_e1df,
};
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::string_view;

impl string_view {
    #[inline]
    pub unsafe fn front(self) -> *const i8 {
        rt::check!(
            !self.__Cr_empty_const_13357(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string_view:425: libc++ Hardening assertion !empty() failed: string_view::front(): string is empty\n"
                    .as_ptr()
            )
        );
        self.__data_.add(0)
    }

    #[inline]
    pub unsafe fn find_first_not_of(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:638: libc++ Hardening assertion __s != nullptr failed: string_view::find_first_not_of(): received nullptr\n".as_ptr()));
        __str_find_first_not_of_i8_usize_e1df(
            self.__Cr_data_const_6cc5d(),
            self.__Cr_size_const_ed89c(),
            __s,
            __pos,
            char_traits_i8::__Cr_length_i8_ptr_e0c70(__s),
        )
    }
}

// [string.view.hash]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __string_view_hash_i8 {
    pub _empty: u8,
}

impl __string_view_hash_i8 {
    #[inline]
    pub unsafe fn call(self, __val: string_view) -> usize {
        __do_string_hash_const_i8_ptr(
            __val.__Cr_data_const_6cc5d(),
            __val.__Cr_data_const_6cc5d().add(__val.__Cr_size_const_ed89c()),
        )
    }
}
