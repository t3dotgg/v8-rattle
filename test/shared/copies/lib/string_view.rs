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
use crate::lib::iterator::{__wrap_iter, sub_wrap_iter, sub_wrap_iter_ptr_ptr___wrap_iter};
use crate::lib::memory::to_address;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;

impl basic_string_view<i8, CharTraitsI8> {
    #[inline]
    pub unsafe fn with_begin_str(__begin: *const i8, __end: *const i8) -> Self {
        let this =
            Self { __data: __begin, __size: rt::ptr_diff(__end, __begin) as usize, _of: std::marker::PhantomData };
        rt::check!(rt::ptr_diff(__end, __begin) >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn with_begin_i8(__begin: __wrap_iter<*mut i8>, __end: __wrap_iter<*mut i8>) -> Self {
        let this = Self {
            __data: to_address::<*mut i8>(__begin),
            __size: sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__end, __begin) as usize,
            _of: std::marker::PhantomData,
        };
        rt::check!(sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__end, __begin) >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn with_begin_str___wrap_iter(__begin: __wrap_iter<*const i8>, __end: __wrap_iter<*const i8>) -> Self {
        let this = Self {
            __data: to_address::<*const i8>(__begin),
            __size: sub_wrap_iter::<i8>(__end, __begin) as usize,
            _of: std::marker::PhantomData,
        };
        rt::check!(sub_wrap_iter::<i8>(__end, __begin) >= 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:343: libc++ Hardening assertion (__end - __begin) >= 0 failed: std::string_view::string_view(iterator, sentinel) received invalid range\n".as_ptr()));
        this
    }
}
