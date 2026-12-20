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
use crate::lib::string::{CharTraitsI8, string};

pub unsafe fn quoted(__s: *const string, __delim: i8, __escape: i8) -> __quoted_output_proxy<CharTraitsI8> {
    __quoted_output_proxy::new(string::data(__s), string::data(__s).add(string::size(__s)), __delim, __escape)
}
