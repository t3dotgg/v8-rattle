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
use crate::lib::ios::ios;
use crate::lib::istream::istream;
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
    pub unsafe fn __Cr_new_50368() -> Self { Self { __sbuf_: std::ptr::null_mut::<streambuf>() } }

    #[inline]
    pub unsafe fn __Cr_new_istream_ref_f909f(__s: *mut istream) -> Self {
        Self { __sbuf_: ios::rdbuf(rt::virtual_base_const::<istream, ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn new_streambuf_ptr(__s: *mut streambuf) -> Self { Self { __sbuf_: __s } }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_b2eb5(this: *const Self) -> i8 {
        streambuf::sgetc((*(this as *mut Self)).__sbuf_) as i8
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_76bca(this: *mut Self) -> *mut Self {
        streambuf::sbumpc((*this).__sbuf_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_equal_istreambuf_iterator_i8_ref_const_6e1bf(this: *const Self, __b: *const Self) -> bool {
        Self::__Cr___test_for_eof_const_099d3(this) == Self::__Cr___test_for_eof_const_099d3(__b)
    }
}

#[inline]
pub unsafe fn op_eq_i8_char_traits_i8(__a: *const istreambuf_iterator_i8, __b: *const istreambuf_iterator_i8) -> bool {
    istreambuf_iterator_i8::__Cr_equal_istreambuf_iterator_i8_ref_const_6e1bf(__a, __b)
}
