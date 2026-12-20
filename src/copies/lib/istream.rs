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
use crate::lib::streambuf::streambuf;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::type_traits::__to_unsigned_like;

pub unsafe fn shr(__is: *mut istream, __str: *mut string) -> *mut istream {
    let mut state = ios_base::GOODBIT;
    let sen = basic_istream_sentry::new(__is, false);
    if basic_istream_sentry::to_bool(&raw const sen) {
        string::clear(__str);
        let width = ios_base::width(rt::virtual_base_const::<istream, ios_base>(__is, -3));
        let max_size = string::max_size(__str);
        let n: usize = if width <= 0 {
            max_size
        } else if __to_unsigned_like(width) < max_size {
            width as usize
        } else {
            max_size
        };
        let mut c: usize = 0;
        let ct: *const ctype = {
            rt::temp!(t, locale);
            getloc(t.p(), rt::virtual_base_const::<istream, ios_base>(__is, -3));
            use_facet_ctype(t.live())
        };
        while c < n {
            let i = streambuf::sgetc(ios::rdbuf(rt::virtual_base_const::<istream, ios>(__is, -3)));
            if CharTraitsI8::eq_int_type_2(i, CharTraitsI8::eof_2()) {
                state |= ios_base::EOFBIT;
                break;
            }
            let ch = CharTraitsI8::to_char_type_2(i);
            if ctype::is(ct, ctype_base::SPACE, ch) {
                break;
            }
            string::push_back(__str, ch);
            c += 1;
            streambuf::sbumpc(ios::rdbuf(rt::virtual_base_const::<istream, ios>(__is, -3)));
        }
        ios_base::width_with_wide(rt::virtual_base::<istream, ios_base>(__is, -3), 0);
        if c == 0 {
            state |= ios_base::FAILBIT;
        }
        ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), state);
    }
    __is
}
