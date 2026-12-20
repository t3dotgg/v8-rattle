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
use crate::lib::string::u16string;

impl u16string {
    #[inline]
    pub unsafe fn __Cr_empty_const_f4e16(this: *const Self) -> bool { Self::__Cr_size_const_46945(this) == 0 }

    #[inline]
    pub unsafe fn op_add_assign_u16_ptr(this: *mut Self, __s: *const u16) -> *mut Self {
        Self::append_u16_ptr(this, __s)
    }

    #[inline]
    pub unsafe fn append_u16_ptr(this: *mut Self, __s: *const u16) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr()
            )
        );
        Self::append_u16_ptr_usize(this, __s, char_traits_u16::length(__s))
    }
}
