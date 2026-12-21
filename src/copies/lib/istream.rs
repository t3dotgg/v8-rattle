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
use crate::lib::locale_dir::{ctype, ctype_base, locale, use_facet_ctype};
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::type_traits::__to_unsigned_like;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn shr(__is: Ptr<istream>, __str: Ptr<string>) -> Ptr<istream> {
    let mut state = ios_base::GOODBIT;
    let sen = basic_istream_sentry::new(__is, false);
    if sen.to_bool() {
        __str.clear();
        let width = rt::virtual_base::<istream, ios_base>(__is, -3).width();
        let max_size = __str.max_size();
        let n: usize = if width <= 0 {
            max_size
        } else if __to_unsigned_like(width) < max_size {
            width as usize
        } else {
            max_size
        };
        let mut c: usize = 0;
        let ct: Ptr<ctype> = {
            rt::temp!(t, locale);
            getloc(t.p().raw(), rt::virtual_base::<istream, ios_base>(__is, -3).raw());
            use_facet_ctype(t.live())
        };
        while c < n {
            let i = rt::virtual_base::<istream, ios>(__is, -3).rdbuf().sgetc();
            if CharTraitsI8::eq_int_type_2(i, CharTraitsI8::eof_2()) {
                state |= ios_base::EOFBIT;
                break;
            }
            let ch = CharTraitsI8::to_char_type_2(i);
            if ct.is(ctype_base::SPACE, ch) {
                break;
            }
            __str.push_back(ch);
            c += 1;
            rt::virtual_base::<istream, ios>(__is, -3).rdbuf().sbumpc();
        }
        rt::virtual_base::<istream, ios_base>(__is, -3).width_with_wide(0);
        if c == 0 {
            state |= ios_base::FAILBIT;
        }
        rt::virtual_base::<istream, ios>(__is, -3).setstate(state);
    }
    __is
}
