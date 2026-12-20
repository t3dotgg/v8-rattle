// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/iomanip

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ostream::put_character_sequence::__Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::iomanip::__quoted_output_proxy;
use crate::lib::string::basic_string;

pub unsafe fn __quoted_output_i8_char_traits_i8(
    __os: *mut ostream,
    mut __first: *const i8,
    __last: *const i8,
    __delim: i8,
    __escape: i8,
) -> *mut ostream {
    rt::local!(str_, basic_string<i8>);
    <basic_string<i8>>::ctor(str_);
    let _str = rt::guard(str_);
    <basic_string<i8>>::push_back(str_, __delim);
    while __first != __last {
        if char_traits_i8::__Cr_eq_i8_i8_c43fb(*__first, __escape)
            || char_traits_i8::__Cr_eq_i8_i8_c43fb(*__first, __delim)
        {
            <basic_string<i8>>::push_back(str_, __escape);
        }
        <basic_string<i8>>::push_back(str_, *__first);
        __first = __first.add(1);
    }
    <basic_string<i8>>::push_back(str_, __delim);
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99(
        __os,
        <basic_string<i8>>::__Cr_data_2ff9e(str_),
        <basic_string<i8>>::__Cr_size_const_a6eef(str_),
    )
}

pub unsafe fn quoted_i8(__s: *const i8, __delim: i8, __escape: i8) -> __quoted_output_proxy<()> {
    let mut end = __s;
    while *end != 0 {
        end = end.add(1);
    }
    __quoted_output_proxy::<()>::new(__s, end, __delim, __escape)
}
