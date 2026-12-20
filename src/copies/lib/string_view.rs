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
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::__string::char_traits::{
    __str_find_i8_usize_26d2, __str_find_i8_usize_d1d0, __str_rfind_i8_usize_4210, __str_rfind_i8_usize_bf41,
};

/// TODO: This is a workaround for some vendors to carry a downstream diff to accept `nullptr` in
///       string_view constructors. This can be refactored when this exact form isn't needed anymore.
#[inline]
pub unsafe fn __char_traits_length_checked_char_traits_u16(__s: *const u16) -> usize {
    // This needs to be a single statement for C++11 constexpr
    rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:278: libc++ Hardening assertion __s != nullptr failed: null pointer passed to non-null argument of char_traits<...>::length\n".as_ptr()));
    char_traits_u16::length(__s)
}

impl basic_string_view<u16, char_traits_u16> {
    #[inline]
    pub unsafe fn new_u16_ptr(__s: *const u16) -> Self {
        Self { __data_: __s, __size_: __char_traits_length_checked_char_traits_u16(__s), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn compare_u16string_view(self, __sv: Self) -> i32 {
        let rlen = self.size().min(__sv.size());
        let mut retval = char_traits_u16::compare(self.data(), __sv.data(), rlen);
        // first __rlen chars matched
        if retval == 0 {
            retval = if self.size() == __sv.size() {
                0
            } else if self.size() < __sv.size() {
                -1
            } else {
                1
            };
        }
        retval
    }
}

impl basic_string_view<i8, char_traits_i8> {
    #[inline]
    pub unsafe fn back(self) -> *const i8 {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string_view:429: libc++ Hardening assertion !empty() failed: string_view::back(): string is empty\n"
                    .as_ptr()
            )
        );
        self.__data_.add(self.__size_.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn remove_suffix(this: *mut Self, __n: usize) {
        rt::check!(__n <= (*this).size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:442: libc++ Hardening assertion __n <= size() failed: remove_suffix() can't remove more than size()\n".as_ptr()));
        (*this).__size_ = (*this).__size_.wrapping_sub(__n);
    }

    #[inline]
    pub unsafe fn compare_usize_usize_string_view_usize_usize_const(
        self,
        __pos1: usize,
        __n1: usize,
        __sv: Self,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        self.__Cr_substr_usize_usize_const_620df(__pos1, __n1)
            .__Cr_compare_string_view_const_7c27c(__sv.__Cr_substr_usize_usize_const_620df(__pos2, __n2))
    }

    /// find
    #[inline]
    pub unsafe fn find_string_view(self, __s: Self, __pos: usize) -> usize {
        __str_find_i8_usize_26d2(self.data(), self.size(), __s.data(), __pos, __s.size())
    }

    #[inline]
    pub unsafe fn find(self, __c: i8, __pos: usize) -> usize {
        __str_find_i8_usize_d1d0(self.data(), self.size(), __c, __pos)
    }

    #[inline]
    pub unsafe fn __Cr_find_i8_ptr_usize_const_47807(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:535: libc++ Hardening assertion __s != nullptr failed: string_view::find(): received nullptr\n".as_ptr()));
        __str_find_i8_usize_26d2(self.data(), self.size(), __s, __pos, char_traits_i8::__Cr_length_i8_ptr_e0c70(__s))
    }

    #[inline]
    pub unsafe fn rfind(self, __c: i8, __pos: usize) -> usize {
        __str_rfind_i8_usize_4210(self.data(), self.size(), __c, __pos)
    }

    #[inline]
    pub unsafe fn __Cr_rfind_i8_ptr_usize_const_7158e(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:560: libc++ Hardening assertion __s != nullptr failed: string_view::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i8_usize_bf41(self.data(), self.size(), __s, __pos, char_traits_i8::__Cr_length_i8_ptr_e0c70(__s))
    }

    #[inline]
    pub unsafe fn find_last_of(self, __c: i8, __pos: usize) -> usize { self.rfind(__c, __pos) }

    #[inline]
    pub unsafe fn __Cr_starts_with_string_view_const_5617b(self, __s: Self) -> bool {
        self.size() >= __s.size() && self.__Cr_compare_usize_usize_string_view_const_bc1ec(0, __s.size(), __s) == 0
    }

    #[inline]
    pub unsafe fn __Cr_starts_with_i8_ptr_const_e23b3(self, __s: *const i8) -> bool {
        self.__Cr_starts_with_string_view_const_5617b(Self::__Cr_new_i8_ptr_1bb49(__s))
    }
}

#[inline]
pub unsafe fn op_cmp_u16_char_traits_u16(
    __lhs: basic_string_view<u16, char_traits_u16>,
    __rhs: basic_string_view<u16, char_traits_u16>,
) -> strong_ordering {
    // [string.view]/4
    let l_1 = __lhs.compare_u16string_view(__rhs);
    if l_1 < 0 {
        strong_ordering::less
    } else if l_1 > 0 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}
