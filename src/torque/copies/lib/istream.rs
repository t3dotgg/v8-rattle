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
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::streambuf::basic_streambuf;

impl basic_istream {
    pub unsafe fn read(this: *mut Self, __s: *mut i8, __n: isize) -> *mut Self {
        let mut state = ios_base::GOODBIT;
        (*this).__gc = 0;
        let sen: basic_istream_sentry = basic_istream_sentry::new(this, true);
        if basic_istream_sentry::to_bool(&raw const sen) {
            'tried: {
                'caught: {
                    rt::tried!();
                    (*this).__gc = basic_streambuf::sgetn(
                        basic_ios::rdbuf(rt::virtual_base::<Self, basic_ios>(this, -3)),
                        __s,
                        __n,
                    );
                    if (*this).__gc != __n {
                        state |= ios_base::FAILBIT | ios_base::EOFBIT;
                    }
                    break 'tried;
                }
                if let Some(caught) = rt::caught_any() {
                    state |= ios_base::BADBIT;
                    ios_base::__setstate_nothrow(rt::virtual_base::<Self, ios_base>(this, -3), state);
                    if (basic_ios::exceptions(rt::virtual_base::<Self, basic_ios>(this, -3)) & ios_base::BADBIT) != 0 {
                        rt::throw_again();
                        return rt::nothing();
                    }
                }
            }
        } else {
            state |= ios_base::FAILBIT;
        }
        basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), state);
        this
    }
}
