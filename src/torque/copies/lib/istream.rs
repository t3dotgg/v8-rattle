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
use crate::lib::ios::{ios, ios_base};
use rt::{Place as _, Ptr, Text as _};

impl istream {
    pub unsafe fn read(&self, __s: Ptr<i8>, __n: isize) -> Ptr<Self> {
        let mut state = ios_base::GOODBIT;
        self.m().__gc = 0;
        let sen: basic_istream_sentry = basic_istream_sentry::new(self.p(), true);
        if sen.to_bool() {
            'tried: {
                'caught: {
                    rt::tried!();
                    self.m().__gc = rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf().sgetn(__s, __n);
                    if self.__gc != __n {
                        state |= ios_base::FAILBIT | ios_base::EOFBIT;
                    }
                    break 'tried;
                }
                if let Some(caught) = rt::caught_any() {
                    state |= ios_base::BADBIT;
                    rt::virtual_base::<Self, ios_base>(self.p(), -3).__setstate_nothrow(state);
                    if (rt::virtual_base::<Self, ios>(self.p(), -3).exceptions() & ios_base::BADBIT) != 0 {
                        rt::throw_again();
                        return rt::nothing();
                    }
                }
            }
        } else {
            state |= ios_base::FAILBIT;
        }
        rt::virtual_base::<Self, ios>(self.p(), -3).setstate(state);
        self.p()
    }
}
