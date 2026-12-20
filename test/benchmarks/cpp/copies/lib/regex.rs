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

use crate::lib::regex::{basic_regex, match_flag_type, match_results};
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn regex_search(__s: *const basic_string<i8>, __e: *const basic_regex, __flags: match_flag_type) -> bool {
    rt::scoped!(match_results<*const i8>, mc = match_results::<*const i8>::new());
    basic_regex::__search(
        __e,
        <basic_string<i8>>::data(__s),
        <basic_string<i8>>::data(__s).add(<basic_string<i8>>::size(__s)),
        &raw mut mc,
        __flags,
    )
}
