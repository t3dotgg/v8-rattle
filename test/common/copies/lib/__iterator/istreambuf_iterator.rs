// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/istreambuf_iterator.h

use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::streambuf::streambuf;

impl istreambuf_iterator_i8 {
    #[inline]
    pub unsafe fn __Cr___test_for_eof_const_099d3(this: *const Self) -> bool {
        if !(*(this as *mut Self)).__sbuf_.is_null()
            && char_traits_i8::__Cr_eq_int_type_i32_i32_71830(
                streambuf::sgetc((*(this as *mut Self)).__sbuf_),
                char_traits_i8::__Cr_eof_ddc83(),
            )
        {
            (*(this as *mut Self)).__sbuf_ = std::ptr::null_mut::<streambuf>();
        }
        (*(this as *mut Self)).__sbuf_.is_null()
    }

    #[inline]
    pub unsafe fn new_streambuf_ptr(__s: *mut streambuf) -> Self { Self { __sbuf_: __s } }

    #[inline]
    pub unsafe fn __Cr_equal_istreambuf_iterator_i8_ref_const_6e1bf(this: *const Self, __b: *const Self) -> bool {
        Self::__Cr___test_for_eof_const_099d3(this) == Self::__Cr___test_for_eof_const_099d3(__b)
    }
}

#[inline]
pub unsafe fn op_eq_i8_char_traits_i8(__a: *const istreambuf_iterator_i8, __b: *const istreambuf_iterator_i8) -> bool {
    istreambuf_iterator_i8::__Cr_equal_istreambuf_iterator_i8_ref_const_6e1bf(__a, __b)
}
