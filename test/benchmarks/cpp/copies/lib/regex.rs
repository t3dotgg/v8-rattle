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

use crate::lib::regex::{match_flag_type, match_results, regex};
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn regex_search_char_traits_i8_723e(
    __s: *const basic_string<i8>,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    let mut mc = match_results::<*const i8>::__Cr_new_2ab3a();
    let _mc = rt::guard(&raw mut mc);
    regex::__search_allocator_csub_match(
        __e,
        <basic_string<i8>>::__Cr_data_const_40dc9(__s),
        <basic_string<i8>>::__Cr_data_const_40dc9(__s).add(<basic_string<i8>>::__Cr_size_const_a6eef(__s)),
        &raw mut mc,
        __flags,
    )
}
