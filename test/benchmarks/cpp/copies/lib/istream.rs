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
use crate::lib::istream::__input_arithmetic;
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::locale_dir::locale;
use crate::test_::common::copies::lib::locale_dir::{num_get, use_facet};

impl basic_istream {
    pub unsafe fn shr(this: *mut Self, __n: *mut isize) -> *mut Self { __input_arithmetic::<isize>(this, __n) }

    pub unsafe fn shr_i32(this: *mut Self, __n: *mut i32) -> *mut Self {
        __input_arithmetic_with_numeric_limits(this, __n)
    }
}

pub unsafe fn __input_arithmetic_with_numeric_limits(__is: *mut basic_istream, __n: *mut i32) -> *mut basic_istream {
    let mut state = ios_base::GOODBIT;
    let s = basic_istream_sentry::new(__is, false);
    if basic_istream_sentry::to_bool(&raw const s) {
        let mut temp: isize = 0;
        {
            rt::temp!(t, locale);
            getloc(t.p(), rt::virtual_base_const::<basic_istream, ios_base>(__is, -3));
            num_get::get(
                use_facet(t.live()),
                istreambuf_iterator::from_istream(__is),
                istreambuf_iterator::new(),
                rt::virtual_base::<basic_istream, ios_base>(__is, -3),
                &raw mut state,
                &raw mut temp,
            );
        }
        if temp < i32::MIN as isize {
            state |= ios_base::FAILBIT;
            *__n = i32::MIN;
        } else if temp > i32::MAX as isize {
            state |= ios_base::FAILBIT;
            *__n = i32::MAX;
        } else {
            *__n = temp as i32;
        }
        basic_ios::setstate(rt::virtual_base::<basic_istream, basic_ios>(__is, -3), state);
    }
    __is
}
