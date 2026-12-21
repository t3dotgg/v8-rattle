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
use crate::lib::istream::__input_arithmetic;
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::locale_dir::locale;
use crate::test_::common::copies::lib::locale_dir::use_facet;
use rt::{Place as _, Ptr, Text as _};

impl istream {
    pub unsafe fn shr(&self, __n: Ptr<isize>) -> Ptr<Self> { __input_arithmetic(self.p(), __n) }

    pub unsafe fn shr_i32(&self, __n: Ptr<i32>) -> Ptr<Self> { __input_arithmetic_with_numeric_limits(self.p(), __n) }
}

pub unsafe fn __input_arithmetic_with_numeric_limits(__is: Ptr<istream>, __n: Ptr<i32>) -> Ptr<istream> {
    let mut state = ios_base::GOODBIT;
    let s = basic_istream_sentry::new(__is, false);
    if s.to_bool() {
        let mut temp: isize = 0;
        {
            rt::temp!(t, locale);
            getloc(t.p().raw(), rt::virtual_base::<istream, ios_base>(__is, -3).raw());
            use_facet(t.live()).get(
                istreambuf_iterator::from_istream(__is),
                istreambuf_iterator::new(),
                rt::virtual_base::<istream, ios_base>(__is, -3),
                state.p(),
                temp.p(),
            );
        }
        if temp < i32::MIN as isize {
            state |= ios_base::FAILBIT;
            *__n.m() = i32::MIN;
        } else if temp > i32::MAX as isize {
            state |= ios_base::FAILBIT;
            *__n.m() = i32::MAX;
        } else {
            *__n.m() = temp as i32;
        }
        rt::virtual_base::<istream, ios>(__is, -3).setstate(state);
    }
    __is
}
