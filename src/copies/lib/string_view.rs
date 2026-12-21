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
use crate::lib::string::{CharTraitsI8, __str_find, __str_find_with_n, __str_rfind};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::string::__str_rfind_i8;
use rt::{Place as _, Ptr, Text as _};

impl string_view {
    #[inline]
    pub unsafe fn back(self) -> Ptr<i8> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string_view:429: libc++ Hardening assertion !empty() failed: string_view::back(): string is empty\n"
                    .as_ptr() as *mut i8
            )
        );
        self.__data.add(self.__size.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn remove_suffix(&self, __n: usize) {
        rt::check!(__n <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:442: libc++ Hardening assertion __n <= size() failed: remove_suffix() can't remove more than size()\n".as_ptr() as *mut i8));
        self.m().__size = self.__size.wrapping_sub(__n);
    }

    #[inline]
    pub unsafe fn compare_usize_with_pos2(
        self,
        __pos1: usize,
        __n1: usize,
        __sv: Self,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        self.substr_i8(__pos1, __n1).compare(__sv.substr_i8(__pos2, __n2))
    }

    /// find
    #[inline]
    pub unsafe fn find(self, __s: Self, __pos: usize) -> usize {
        __str_find_with_n::<_, CharTraitsI8>(self.data(), self.size(), __s.data(), __pos, __s.size())
    }

    #[inline]
    pub unsafe fn find_i8(self, __c: i8, __pos: usize) -> usize {
        __str_find::<_, CharTraitsI8>(self.data(), self.size(), __c, __pos)
    }

    #[inline]
    pub unsafe fn find_str_2(self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:535: libc++ Hardening assertion __s != nullptr failed: string_view::find(): received nullptr\n".as_ptr() as *mut i8));
        __str_find_with_n::<_, CharTraitsI8>(self.data(), self.size(), __s, __pos, CharTraitsI8::length_2(__s))
    }

    #[inline]
    pub unsafe fn rfind_i8(self, __c: i8, __pos: usize) -> usize {
        __str_rfind::<_, CharTraitsI8>(self.data(), self.size(), __c, __pos)
    }

    #[inline]
    pub unsafe fn rfind_str_2(self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:560: libc++ Hardening assertion __s != nullptr failed: string_view::rfind(): received nullptr\n".as_ptr() as *mut i8));
        __str_rfind_i8(self.data(), self.size(), __s, __pos, CharTraitsI8::length_2(__s))
    }

    #[inline]
    pub unsafe fn find_last_of(self, __c: i8, __pos: usize) -> usize { self.rfind_i8(__c, __pos) }

    #[inline]
    pub unsafe fn starts_with_2(self, __s: Self) -> bool {
        self.size() >= __s.size() && self.compare_usize_2(0, __s.size(), __s) == 0
    }

    #[inline]
    pub unsafe fn starts_with_str_2(self, __s: Ptr<i8>) -> bool { self.starts_with_2(Self::from_value(__s)) }
}
