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

use crate::copies::lib::istream::{basic_istream, basic_istream_sentry};
use crate::imports::getloc;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::locale_dir::{Get, locale};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::CharTraitsI8;
use crate::test_::common::copies::lib::locale_dir::{num_get, use_facet};

pub unsafe fn __input_arithmetic<_Tp: Copy>(__is: *mut basic_istream, __n: *mut _Tp) -> *mut basic_istream
where
    num_get: Get<_Tp>,
{
    let mut state = ios_base::GOODBIT;
    let s = basic_istream_sentry::new(__is, false);
    if basic_istream_sentry::to_bool(&raw const s) {
        {
            rt::temp!(t, locale);
            getloc(t.p(), rt::virtual_base_const::<basic_istream, ios_base>(__is, -3));
            <num_get as Get<_Tp>>::get(
                use_facet(t.live()),
                istreambuf_iterator::from_istream(__is),
                istreambuf_iterator::new(),
                rt::virtual_base::<basic_istream, ios_base>(__is, -3),
                &raw mut state,
                __n,
            );
        }
        basic_ios::setstate(rt::virtual_base::<basic_istream, basic_ios>(__is, -3), state);
    }
    __is
}

impl basic_istream {
    pub unsafe fn shr_usize(this: *mut Self, __n: *mut usize) -> *mut Self { __input_arithmetic::<usize>(this, __n) }

    pub unsafe fn get(this: *mut Self) -> i32 {
        let mut state = ios_base::GOODBIT;
        (*this).__gc = 0;
        let mut r = CharTraitsI8::eof_2();
        let s = basic_istream_sentry::new(this, true);
        if basic_istream_sentry::to_bool(&raw const s) {
            r = basic_streambuf::sbumpc(basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)));
            if CharTraitsI8::eq_int_type_2(r, CharTraitsI8::eof_2()) {
                state |= ios_base::FAILBIT | ios_base::EOFBIT;
            } else {
                (*this).__gc = 1;
            }
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), state);
        }
        r
    }

    pub unsafe fn peek(this: *mut Self) -> i32 {
        let mut state = ios_base::GOODBIT;
        (*this).__gc = 0;
        let mut r = CharTraitsI8::eof_2();
        let sen = basic_istream_sentry::new(this, true);
        if basic_istream_sentry::to_bool(&raw const sen) {
            r = basic_streambuf::sgetc(basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)));
            if CharTraitsI8::eq_int_type_2(r, CharTraitsI8::eof_2()) {
                state |= ios_base::EOFBIT;
            }
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), state);
        }
        r
    }

    pub unsafe fn putback(this: *mut Self, __c: i8) -> *mut Self {
        let mut state = basic_ios::rdstate(rt::virtual_base::<Self, basic_ios>(this, -3)) & !ios_base::EOFBIT;
        (*this).__gc = 0;
        basic_ios::clear(rt::virtual_base::<Self, basic_ios>(this, -3), state);
        let sen = basic_istream_sentry::new(this, true);
        if basic_istream_sentry::to_bool(&raw const sen) {
            if basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)).is_null()
                || basic_streambuf::sputbackc(basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)), __c)
                    == CharTraitsI8::eof_2()
            {
                state |= ios_base::BADBIT;
            }
        } else {
            state |= ios_base::FAILBIT;
        }
        basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), state);
        this
    }
}
