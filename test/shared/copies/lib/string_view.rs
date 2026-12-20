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
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __Cr_op_sub_T_T_218_d2053, __wrap_iter};
use crate::lib::__memory::pointer_traits::to_address;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

impl basic_string_view<i8, char_traits_i8> {
    #[inline]
    pub unsafe fn new_const_i8_ptr_const_i8_ptr(__begin: *const i8, __end: *const i8) -> Self {
        let this =
            Self { __data_: __begin, __size_: rt::ptr_diff(__end, __begin) as usize, _of: std::marker::PhantomData };
        rt::check!(rt::ptr_diff(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn new_fa84(__begin: __wrap_iter<*mut i8>, __end: __wrap_iter<*mut i8>) -> Self {
        let this = Self {
            __data_: to_address::<*mut i8>(__begin),
            __size_: __Cr_op_sub_T_T_218_cf9af::<i8>(__end, __begin) as usize,
            _of: std::marker::PhantomData,
        };
        rt::check!(__Cr_op_sub_T_T_218_cf9af::<i8>(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn new_e39a(__begin: __wrap_iter<*const i8>, __end: __wrap_iter<*const i8>) -> Self {
        let this = Self {
            __data_: to_address::<*const i8>(__begin),
            __size_: __Cr_op_sub_T_T_218_d2053::<i8>(__end, __begin) as usize,
            _of: std::marker::PhantomData,
        };
        rt::check!(__Cr_op_sub_T_T_218_d2053::<i8>(__end, __begin) >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }
}
