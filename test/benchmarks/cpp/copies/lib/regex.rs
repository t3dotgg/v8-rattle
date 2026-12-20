// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/regex

use crate::lib::regex::{cmatch, match_flag_type, regex};
use crate::lib::string::string;

#[inline]
pub unsafe fn regex_search(__s: *const string, __e: *const regex, __flags: match_flag_type) -> bool {
    rt::scoped!(cmatch, mc = cmatch::new());
    regex::__search(__e, string::data(__s), string::data(__s).add(string::size(__s)), &raw mut mc, __flags)
}
