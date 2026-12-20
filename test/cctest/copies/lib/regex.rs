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

use crate::lib::iterator::{__wrap_iter, distance_4};
use crate::lib::regex::{NO_UPDATE_POS, basic_regex, bitand_match_flag_type, match_flag_type, match_results, sub_match};
use crate::lib::string::basic_string;

impl sub_match<__wrap_iter<*const i8>> {
    #[inline]
    pub unsafe fn length(this: *const Self) -> isize {
        if (*this).matched {
            distance_4::<__wrap_iter<*const i8>, *const i8>((*this).base.first, (*this).base.second)
        } else {
            0
        }
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) { Self::str(ret, this); }
}

#[inline]
pub unsafe fn regex_search(
    __s: *const basic_string<i8>,
    __m: *mut match_results<__wrap_iter<*const i8>>,
    __e: *const basic_regex,
    __flags: match_flag_type,
) -> bool {
    rt::scoped!(match_results<*const i8>, mc = match_results::<*const i8>::new());
    let r = basic_regex::__search(
        __e,
        <basic_string<i8>>::data(__s),
        <basic_string<i8>>::data(__s).add(<basic_string<i8>>::size(__s)),
        &raw mut mc,
        __flags,
    );
    match_results::<__wrap_iter<*const i8>>::__assign(
        __m,
        <basic_string<i8>>::begin_const(__s),
        <basic_string<i8>>::end_const(__s),
        &raw const mc,
        bitand_match_flag_type(__flags, NO_UPDATE_POS) != 0,
    );
    r
}
