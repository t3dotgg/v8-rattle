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
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::{op_sub_const_i8_ptr, op_sub_i8_ptr};
use crate::src::copies::lib::__memory::pointer_traits::to_address_const_i8;
use crate::test_::shared::copies::lib::__memory::pointer_traits::{
    to_address___wrap_iter_const_i8_ptr, to_address___wrap_iter_i8_ptr,
};

impl string_view {
    #[inline]
    pub unsafe fn new_const_i8_ptr_const_i8_ptr(__begin: *const i8, __end: *const i8) -> Self {
        let this = Self { __data_: to_address_const_i8(__begin), __size_: rt::ptr_diff(__end, __begin) as usize };
        rt::check!(rt::ptr_diff(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn new_fa84(__begin: __wrap_iter_i8_ptr, __end: __wrap_iter_i8_ptr) -> Self {
        let this =
            Self { __data_: to_address___wrap_iter_i8_ptr(__begin), __size_: op_sub_i8_ptr(__end, __begin) as usize };
        rt::check!(op_sub_i8_ptr(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn new_e39a(__begin: __wrap_iter_const_i8_ptr, __end: __wrap_iter_const_i8_ptr) -> Self {
        let this = Self {
            __data_: to_address___wrap_iter_const_i8_ptr(__begin),
            __size_: op_sub_const_i8_ptr(__end, __begin) as usize,
        };
        rt::check!(op_sub_const_i8_ptr(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }
}
