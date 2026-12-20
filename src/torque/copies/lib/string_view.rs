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
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__string::char_traits::{__str_find_i8_usize_dccf, __str_rfind_i8_usize_d1f7, char_traits_i8};
use crate::lib::string_view::string_view;

impl string_view {
    // [string.view.iterators], iterators
    #[inline]
    pub unsafe fn __Cr_begin_const_e9c8b(self) -> __wrap_iter_const_i8_ptr { self.__Cr_cbegin_const_5b5d0() }

    #[inline]
    pub unsafe fn __Cr_end_const_d8221(self) -> __wrap_iter_const_i8_ptr { self.__Cr_cend_const_20f1e() }

    #[inline]
    pub unsafe fn __Cr_cbegin_const_5b5d0(self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_703d8(self.__data_)
    }

    #[inline]
    pub unsafe fn __Cr_cend_const_20f1e(self) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_703d8(self.__data_.add(self.__size_))
    }

    #[inline]
    pub unsafe fn __Cr_empty_const_babf4(self) -> bool { self.__size_ == 0 }

    // [string.view.access], element access
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_7efc0(self, __pos: usize) -> *const i8 {
        rt::check!(__pos < self.__Cr_size_const_0a016(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:417: libc++ Hardening assertion __pos < size() failed: string_view[] index out of bounds\n".as_ptr()));
        self.__data_.add(__pos)
    }

    #[inline]
    pub unsafe fn __Cr_remove_prefix_usize_c66cb(this: *mut Self, __n: usize) {
        rt::check!(__n <= (*this).__Cr_size_const_0a016(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:436: libc++ Hardening assertion __n <= size() failed: remove_prefix() can't remove more than size()\n".as_ptr()));
        (*this).__data_ = (*this).__data_.add(__n);
        (*this).__size_ = (*this).__size_.wrapping_sub(__n);
    }

    #[inline]
    pub unsafe fn __Cr_find_i8_ptr_usize_const_b9ed5(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:535: libc++ Hardening assertion __s != nullptr failed: string_view::find(): received nullptr\n".as_ptr()));
        __str_find_i8_usize_dccf(
            self.__Cr_data_const_9698f(),
            self.__Cr_size_const_0a016(),
            __s,
            __pos,
            char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s),
        )
    }

    #[inline]
    pub unsafe fn __Cr_rfind_i8_ptr_usize_const_d608f(self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:560: libc++ Hardening assertion __s != nullptr failed: string_view::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i8_usize_d1f7(
            self.__Cr_data_const_9698f(),
            self.__Cr_size_const_0a016(),
            __s,
            __pos,
            char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s),
        )
    }

    #[inline]
    pub unsafe fn __Cr_starts_with_i8_ptr_const_2fdc0(this: *const Self, __s: *const i8) -> bool {
        let a_1 = Self::__Cr_new_i8_ptr_5b92d(__s);
        (*this).__Cr_starts_with_string_view_const_2b1d5(a_1)
    }
}

// The dummy default template parameters are used to work around a MSVC issue with mangling, see VSO-409326 for details.
// This applies to the other sufficient overloads below for the other comparison operators.
#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_1(__lhs: string_view, __rhs: string_view) -> bool {
    if __lhs.__Cr_size_const_0a016() != __rhs.__Cr_size_const_0a016() {
        return false;
    }
    string_view::__Cr_compare_string_view_const_96d59(&raw const __lhs, __rhs) == 0
}
