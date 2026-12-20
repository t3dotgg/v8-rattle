// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/ostreambuf_iterator.h

use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::streambuf::streambuf;

impl ostreambuf_iterator_i8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __c: i8) -> *mut Self {
        if !(*this).__sbuf_.is_null()
            && char_traits_i8::__Cr_eq_int_type_i32_i32_71830(
                streambuf::sputc((*this).__sbuf_, __c),
                char_traits_i8::__Cr_eof_ddc83(),
            )
        {
            (*this).__sbuf_ = std::ptr::null_mut::<streambuf>();
        }
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}
