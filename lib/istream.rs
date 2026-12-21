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

use crate::copies::lib::istream::{basic_istream_sentry, istream};
use crate::imports::getloc;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::locale_dir::locale;
use crate::lib::string::CharTraitsI8;
use crate::test_::common::copies::lib::locale_dir::{num_get, use_facet};
use rt::{Place as _, Ptr, Text as _};

pub trait Get<T>: Sized {
    unsafe fn get(
        &self,
        __b: istreambuf_iterator,
        __e: istreambuf_iterator,
        __iob: Ptr<ios_base>,
        __err: Ptr<u32>,
        __v: Ptr<T>,
    ) -> istreambuf_iterator;
}

pub unsafe fn __input_arithmetic<_Tp: Copy>(__is: Ptr<istream>, __n: Ptr<_Tp>) -> Ptr<istream>
where
    num_get: Get<_Tp>,
{
    let mut state = ios_base::GOODBIT;
    let s = basic_istream_sentry::new(__is, false);
    if s.to_bool() {
        {
            rt::temp!(t, locale);
            getloc(t.p().raw(), rt::virtual_base::<istream, ios_base>(__is, -3).raw());
            <num_get as Get<_Tp>>::get(
                &use_facet(t.live()),
                istreambuf_iterator::from_istream(__is),
                istreambuf_iterator::new(),
                rt::virtual_base::<istream, ios_base>(__is, -3),
                state.p(),
                __n,
            );
        }
        rt::virtual_base::<istream, ios>(__is, -3).setstate(state);
    }
    __is
}

impl istream {
    pub unsafe fn shr_usize(&self, __n: Ptr<usize>) -> Ptr<Self> { __input_arithmetic(self.p(), __n) }

    pub unsafe fn get(&self) -> i32 {
        let mut state = ios_base::GOODBIT;
        self.m().__gc = 0;
        let mut r = CharTraitsI8::eof_2();
        let s = basic_istream_sentry::new(self.p(), true);
        if s.to_bool() {
            r = rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().sbumpc();
            if CharTraitsI8::eq_int_type_2(r, CharTraitsI8::eof_2()) {
                state |= ios_base::FAILBIT | ios_base::EOFBIT;
            } else {
                self.m().__gc = 1;
            }
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(state);
        }
        r
    }

    pub unsafe fn peek(&self) -> i32 {
        let mut state = ios_base::GOODBIT;
        self.m().__gc = 0;
        let mut r = CharTraitsI8::eof_2();
        let sen = basic_istream_sentry::new(self.p(), true);
        if sen.to_bool() {
            r = rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().sgetc();
            if CharTraitsI8::eq_int_type_2(r, CharTraitsI8::eof_2()) {
                state |= ios_base::EOFBIT;
            }
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(state);
        }
        r
    }

    pub unsafe fn putback(&self, __c: i8) -> Ptr<Self> {
        let mut state = rt::virtual_base::<Self, ios>(self.p(), -3).rdstate() & !ios_base::EOFBIT;
        self.m().__gc = 0;
        rt::virtual_base::<Self, ios>(self.p(), -3).clear(state);
        let sen = basic_istream_sentry::new(self.p(), true);
        if sen.to_bool() {
            if rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().is_null()
                || rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().sputbackc(__c) == CharTraitsI8::eof_2()
            {
                state |= ios_base::BADBIT;
            }
        } else {
            state |= ios_base::FAILBIT;
        }
        rt::virtual_base::<Self, ios>(self.p(), -3).setstate(state);
        self.p()
    }
}
