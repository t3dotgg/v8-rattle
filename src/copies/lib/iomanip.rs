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
use crate::lib::ostream::{__put_character_sequence_2, ostream};
use crate::lib::string::{CharTraitsI8, string};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __quoted_output(
    __os: Ptr<ostream>,
    mut __first: Ptr<i8>,
    __last: Ptr<i8>,
    __delim: i8,
    __escape: i8,
) -> Ptr<ostream> {
    rt::scoped!(string, str_ = string::new());
    str_.push_back(__delim);
    while __first != __last {
        if CharTraitsI8::eq_2(*__first, __escape) || CharTraitsI8::eq_2(*__first, __delim) {
            str_.push_back(__escape);
        }
        str_.push_back(*__first);
        __first = __first.add(1);
    }
    str_.push_back(__delim);
    __put_character_sequence_2(__os, str_.data_mut(), str_.size())
}

pub unsafe fn quoted(__s: Ptr<i8>, __delim: i8, __escape: i8) -> __quoted_output_proxy<()> {
    let mut end = __s;
    while *end != 0 {
        end = end.add(1);
    }
    __quoted_output_proxy::new(__s, end, __delim, __escape)
}
