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

use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{istream, istream_sentry};
use crate::lib::streambuf::streambuf;

impl istream {
    pub unsafe fn read(this: *mut Self, __s: *mut i8, __n: isize) -> *mut Self {
        let mut state = ios_base::goodbit;
        (*this).__gc_ = 0;
        let sen: istream_sentry = istream_sentry::new(this, true);
        if istream_sentry::to_bool(&raw const sen) {
            'tried: {
                'caught: {
                    rt::tried!();
                    (*this).__gc_ = streambuf::sgetn(ios::rdbuf(rt::virtual_base::<Self, ios>(this, -3)), __s, __n);
                    if (*this).__gc_ != __n {
                        state |= ios_base::failbit | ios_base::eofbit;
                    }
                    break 'tried;
                }
                if let Some(caught) = rt::caught_any() {
                    state |= ios_base::badbit;
                    ios_base::__setstate_nothrow(rt::virtual_base::<Self, ios_base>(this, -3), state);
                    if (ios::exceptions_const(rt::virtual_base::<Self, ios>(this, -3)) & ios_base::badbit) != 0 {
                        rt::throw_again();
                        return rt::nothing();
                    }
                }
            }
        } else {
            state |= ios_base::failbit;
        }
        ios::setstate(rt::virtual_base::<Self, ios>(this, -3), state);
        this
    }
}
