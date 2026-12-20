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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ios::ios;
use crate::lib::istream::istream;
use crate::lib::streambuf::streambuf;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istreambuf_iterator_i8 {
    pub __sbuf_: *mut streambuf,
}

impl istreambuf_iterator_i8 {
    #[inline]
    pub unsafe fn __Cr___test_for_eof_const_d8a4c(this: *const Self) -> bool {
        if !(*(this as *mut Self)).__sbuf_.is_null()
            && char_traits_i8::__Cr_eq_int_type_i32_i32_c2e18(
                streambuf::sgetc((*(this as *mut Self)).__sbuf_),
                char_traits_i8::__Cr_eof_28de6(),
            )
        {
            (*(this as *mut Self)).__sbuf_ = std::ptr::null_mut::<streambuf>();
        }
        (*(this as *mut Self)).__sbuf_.is_null()
    }

    #[inline]
    pub unsafe fn __Cr_new_c0876() -> Self { Self { __sbuf_: std::ptr::null_mut::<streambuf>() } }

    #[inline]
    pub unsafe fn __Cr_new_istream_ref_b0d17(__s: *mut istream) -> Self {
        Self { __sbuf_: ios::rdbuf(rt::virtual_base_const::<istream, ios>(__s, -3)) }
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_b0b2d(this: *const Self) -> i8 {
        streambuf::sgetc((*(this as *mut Self)).__sbuf_) as i8
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_29aa3(this: *mut Self) -> *mut Self {
        streambuf::sbumpc((*this).__sbuf_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_equal_istreambuf_iterator_i8_ref_const_e14a4(this: *const Self, __b: *const Self) -> bool {
        Self::__Cr___test_for_eof_const_d8a4c(this) == Self::__Cr___test_for_eof_const_d8a4c(__b)
    }
}

#[inline]
pub unsafe fn op_eq_i8_char_traits_i8(__a: *const istreambuf_iterator_i8, __b: *const istreambuf_iterator_i8) -> bool {
    istreambuf_iterator_i8::__Cr_equal_istreambuf_iterator_i8_ref_const_e14a4(__a, __b)
}
