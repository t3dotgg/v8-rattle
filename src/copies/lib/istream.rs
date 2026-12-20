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
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__locale_dir::ctype_base::ctype_base;
use crate::lib::__locale_dir::locale::{locale, use_facet_ctype_i8};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::make_unsigned::__to_unsigned_like_isize;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{istream, istream_sentry};
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;

pub unsafe fn op_shr_i8_char_traits_i8_allocator_i8(__is: *mut istream, __str: *mut basic_string<i8>) -> *mut istream {
    let mut state = ios_base::goodbit;
    let sen = istream_sentry::new(__is, false);
    if istream_sentry::to_bool(&raw const sen) {
        <basic_string<i8>>::clear(__str);
        let width = ios_base::width(rt::virtual_base_const::<istream, ios_base>(__is, -3));
        let max_size = <basic_string<i8>>::__Cr_max_size_const_cb217(__str);
        let n: usize = if width <= 0 {
            max_size
        } else if __to_unsigned_like_isize(width) < max_size {
            width as usize
        } else {
            max_size
        };
        let mut c: usize = 0;
        let ct: *const ctype_i8 = {
            rt::temp!(t_1, locale);
            getloc(t_1.p(), rt::virtual_base_const::<istream, ios_base>(__is, -3));
            use_facet_ctype_i8(t_1.live())
        };
        while c < n {
            let i = streambuf::sgetc(ios::rdbuf(rt::virtual_base_const::<istream, ios>(__is, -3)));
            if char_traits_i8::__Cr_eq_int_type_i32_i32_71830(i, char_traits_i8::__Cr_eof_ddc83()) {
                state |= ios_base::eofbit;
                break;
            }
            let ch = char_traits_i8::__Cr_to_char_type_i32_060d1(i);
            if ctype_i8::is(ct, ctype_base::space, ch) {
                break;
            }
            <basic_string<i8>>::push_back(__str, ch);
            c = c.wrapping_add(1);
            streambuf::sbumpc(ios::rdbuf(rt::virtual_base_const::<istream, ios>(__is, -3)));
        }
        ios_base::width_isize(rt::virtual_base::<istream, ios_base>(__is, -3), 0);
        if c == 0 {
            state |= ios_base::failbit;
        }
        ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), state);
    }
    __is
}
