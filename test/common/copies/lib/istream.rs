// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/istream

use crate::imports::getloc;
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{istream, istream_sentry};
use crate::lib::streambuf::streambuf;
use crate::test_::common::copies::lib::__locale_dir::locale::use_facet_num_get_i8;
use crate::test_::common::copies::lib::__locale_dir::num::num_get_i8;

pub unsafe fn __input_arithmetic_usize_i8_char_traits_i8(__is: *mut istream, __n: *mut usize) -> *mut istream {
    let mut state: u32 = ios_base::goodbit;
    let s = istream_sentry::new(__is, false);
    if istream_sentry::to_bool(&raw const s) {
        {
            rt::temp!(t_1, locale);
            getloc(t_1.p(), rt::virtual_base_const::<istream, ios_base>(__is, -3));
            num_get_i8::get_usize_ref(
                use_facet_num_get_i8(t_1.live()),
                istreambuf_iterator_i8::__Cr_new_istream_ref_f909f(__is),
                istreambuf_iterator_i8::__Cr_new_50368(),
                rt::virtual_base::<istream, ios_base>(__is, -3),
                &raw mut state,
                __n,
            );
        }
        ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), state);
    }
    __is
}

impl istream {
    pub unsafe fn op_shr_usize_ref(this: *mut Self, __n: *mut usize) -> *mut Self {
        __input_arithmetic_usize_i8_char_traits_i8(this, __n)
    }

    pub unsafe fn get(this: *mut Self) -> i32 {
        let mut state: u32 = ios_base::goodbit;
        (*this).__gc_ = 0;
        let mut r = char_traits_i8::__Cr_eof_ddc83();
        let s = istream_sentry::new(this, true);
        if istream_sentry::to_bool(&raw const s) {
            r = streambuf::sbumpc(ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)));
            if char_traits_i8::__Cr_eq_int_type_i32_i32_71830(r, char_traits_i8::__Cr_eof_ddc83()) {
                state |= ios_base::failbit | ios_base::eofbit;
            } else {
                (*this).__gc_ = 1;
            }
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), state);
        }
        r
    }

    pub unsafe fn peek(this: *mut Self) -> i32 {
        let mut state: u32 = ios_base::goodbit;
        (*this).__gc_ = 0;
        let mut r = char_traits_i8::__Cr_eof_ddc83();
        let sen = istream_sentry::new(this, true);
        if istream_sentry::to_bool(&raw const sen) {
            r = streambuf::sgetc(ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)));
            if char_traits_i8::__Cr_eq_int_type_i32_i32_71830(r, char_traits_i8::__Cr_eof_ddc83()) {
                state |= ios_base::eofbit;
            }
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), state);
        }
        r
    }

    pub unsafe fn putback(this: *mut Self, __c: i8) -> *mut Self {
        let mut state: u32 = ios::rdstate(rt::virtual_base::<Self, ios>(this, -3)) & !ios_base::eofbit;
        (*this).__gc_ = 0;
        ios::clear(rt::virtual_base::<Self, ios>(this, -3), state);
        let sen = istream_sentry::new(this, true);
        if istream_sentry::to_bool(&raw const sen) {
            if ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)).is_null()
                || streambuf::sputbackc(ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)), __c)
                    == char_traits_i8::__Cr_eof_ddc83()
            {
                state |= ios_base::badbit;
            }
        } else {
            state |= ios_base::failbit;
        }
        ios::setstate(rt::virtual_base::<Self, ios>(this, -3), state);
        this
    }
}
