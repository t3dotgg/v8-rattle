// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__string::char_traits::char_traits_u16;
use crate::src::copies::lib::string::u16string;

impl u16string {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, __pos: usize) -> *mut u16 {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1277: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__get_pointer(this).add(__pos)
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __s: *const u16) -> *mut Self { Self::append(this, __s) }

    #[inline]
    pub unsafe fn append(this: *mut Self, __s: *const u16) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr()
            )
        );
        Self::append_usize(this, __s, char_traits_u16::length(__s))
    }
}
