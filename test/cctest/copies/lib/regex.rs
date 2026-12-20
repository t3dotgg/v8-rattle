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

use crate::lib::iterator::{__wrap_iter, distance_2};
use crate::lib::regex::{NO_UPDATE_POS, bitand_match_flag_type, cmatch, match_flag_type, regex, smatch, ssub_match};
use crate::lib::string::string;

impl ssub_match {
    #[inline]
    pub unsafe fn length(this: *const Self) -> isize {
        if (*this).matched {
            distance_2::<__wrap_iter<*const i8>, *const i8>((*this).base.first, (*this).base.second)
        } else {
            0
        }
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut string, this: *const Self) { Self::str(ret, this); }
}

#[inline]
pub unsafe fn regex_search(__s: *const string, __m: *mut smatch, __e: *const regex, __flags: match_flag_type) -> bool {
    rt::scoped!(cmatch, mc = cmatch::new());
    let r = regex::__search(__e, string::data(__s), string::data(__s).add(string::size(__s)), &raw mut mc, __flags);
    smatch::__assign(
        __m,
        string::begin(__s),
        string::end(__s),
        &raw const mc,
        bitand_match_flag_type(__flags, NO_UPDATE_POS) != 0,
    );
    r
}
