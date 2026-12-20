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

use crate::lib::iomanip::__quoted_output_proxy;
use crate::lib::ostream::{__put_character_sequence_2, basic_ostream};
use crate::lib::string::{CharTraitsI8, basic_string};

pub unsafe fn __quoted_output(
    __os: *mut basic_ostream,
    mut __first: *const i8,
    __last: *const i8,
    __delim: i8,
    __escape: i8,
) -> *mut basic_ostream {
    rt::object!(basic_string<i8>, str_ = <basic_string<i8>>::construct());
    <basic_string<i8>>::push_back(str_, __delim);
    while __first != __last {
        if CharTraitsI8::eq_2(*__first, __escape) || CharTraitsI8::eq_2(*__first, __delim) {
            <basic_string<i8>>::push_back(str_, __escape);
        }
        <basic_string<i8>>::push_back(str_, *__first);
        __first = __first.add(1);
    }
    <basic_string<i8>>::push_back(str_, __delim);
    __put_character_sequence_2(__os, <basic_string<i8>>::data_mut(str_), <basic_string<i8>>::size(str_))
}

pub unsafe fn quoted(__s: *const i8, __delim: i8, __escape: i8) -> __quoted_output_proxy<()> {
    let mut end = __s;
    while *end != 0 {
        end = end.add(1);
    }
    __quoted_output_proxy::new(__s, end, __delim, __escape)
}
