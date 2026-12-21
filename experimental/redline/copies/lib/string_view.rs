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
use crate::lib::string::{CharTraitsI8, __do_string_hash, __str_find_first_not_of};
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

impl string_view {
    #[inline]
    pub unsafe fn front(self) -> Ptr<i8> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string_view:425: libc++ Hardening assertion !empty() failed: string_view::front(): string is empty\n"
                    .as_ptr() as *mut i8
            )
        );
        self.__data.add(0)
    }

    #[inline]
    pub unsafe fn find_first_not_of(self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string_view:638: libc++ Hardening assertion __s != nullptr failed: string_view::find_first_not_of(): received nullptr\n".as_ptr() as *mut i8));
        __str_find_first_not_of::<_, CharTraitsI8>(self.data(), self.size(), __s, __pos, CharTraitsI8::length_2(__s))
    }
}

/// [string.view.hash]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __string_view_hash {
    pub _empty: u8,
}

impl __string_view_hash {
    #[inline]
    pub unsafe fn call(self, __val: string_view) -> usize {
        __do_string_hash(__val.data(), __val.data().add(__val.size()))
    }
}
