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

use crate::lib::__iterator::distance::distance___wrap_iter_const_i8_ptr;
use crate::lib::regex::{__no_update_pos_, cmatch, match_flag_type, op_and, regex, smatch, ssub_match};
use crate::lib::string::string;

impl ssub_match {
    #[inline]
    pub unsafe fn length(this: *const Self) -> isize {
        if (*this).matched { distance___wrap_iter_const_i8_ptr((*this).base.first, (*this).base.second) } else { 0 }
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut string, this: *const Self) { Self::str_(ret, this); }
}

#[inline]
pub unsafe fn regex_search_char_traits_i8_a955(
    __s: *const string,
    __m: *mut smatch,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    let mut mc = cmatch::new();
    let ___mc = rt::guard(&raw mut mc);
    let r = regex::__search_allocator_csub_match(
        __e,
        string::data_const(__s),
        string::data_const(__s).add(string::size(__s)),
        &raw mut mc,
        __flags,
    );
    smatch::__assign_const_i8_ptr_b80f(
        __m,
        string::begin_const(__s),
        string::end_const(__s),
        &raw const mc,
        op_and(__flags, __no_update_pos_) != 0,
    );
    r
}
