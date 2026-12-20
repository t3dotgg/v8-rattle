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
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__locale_dir::locale::locale;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{istream, istream_sentry};
use crate::test_::common::copies::lib::__locale_dir::locale::use_facet_num_get_i8;
use crate::test_::common::copies::lib::__locale_dir::num::num_get_i8;

pub unsafe fn __input_arithmetic_isize_i8_char_traits_i8(__is: *mut istream, __n: *mut isize) -> *mut istream {
    let mut state: u32 = ios_base::goodbit;
    let s = istream_sentry::new(__is, false);
    if istream_sentry::to_bool(&raw const s) {
        {
            rt::temp!(t_1, locale);
            getloc(t_1.p(), rt::virtual_base_const::<istream, ios_base>(__is, -3));
            num_get_i8::get(
                use_facet_num_get_i8(t_1.live()),
                istreambuf_iterator_i8::__Cr_new_istream_ref_f909f(__is),
                istreambuf_iterator_i8::__Cr_new_50368(),
                rt::virtual_base::<istream, ios_base>(__is, -3),
                &raw mut state,
                __n,
            );
        }
        ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), state);
    }
    __is
}

impl istream {
    pub unsafe fn op_shr_isize_ref(this: *mut Self, __n: *mut isize) -> *mut Self {
        __input_arithmetic_isize_i8_char_traits_i8(this, __n)
    }
}

pub unsafe fn __input_arithmetic_with_numeric_limits_i32_i8_char_traits_i8(
    __is: *mut istream,
    __n: *mut i32,
) -> *mut istream {
    let mut state: u32 = ios_base::goodbit;
    let s = istream_sentry::new(__is, false);
    if istream_sentry::to_bool(&raw const s) {
        let mut temp: isize = 0;
        {
            rt::temp!(t_1, locale);
            getloc(t_1.p(), rt::virtual_base_const::<istream, ios_base>(__is, -3));
            num_get_i8::get(
                use_facet_num_get_i8(t_1.live()),
                istreambuf_iterator_i8::__Cr_new_istream_ref_f909f(__is),
                istreambuf_iterator_i8::__Cr_new_50368(),
                rt::virtual_base::<istream, ios_base>(__is, -3),
                &raw mut state,
                &raw mut temp,
            );
        }
        if temp < i32::MIN as isize {
            state |= ios_base::failbit;
            *__n = i32::MIN;
        } else if temp > i32::MAX as isize {
            state |= ios_base::failbit;
            *__n = i32::MAX;
        } else {
            *__n = temp as i32;
        }
        ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), state);
    }
    __is
}

impl istream {
    pub unsafe fn op_shr(this: *mut Self, __n: *mut i32) -> *mut Self {
        __input_arithmetic_with_numeric_limits_i32_i8_char_traits_i8(this, __n)
    }
}
