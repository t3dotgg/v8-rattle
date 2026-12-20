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

use crate::lib::__iterator::distance::__Cr_distance_T_T_73_c1179;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::regex::{__no_update_pos_, match_flag_type, match_results, op_and, regex, sub_match};
use crate::lib::string::basic_string;

impl sub_match<__wrap_iter<*const i8>> {
    #[inline]
    pub unsafe fn length(this: *const Self) -> isize {
        if (*this).matched { __Cr_distance_T_T_73_c1179::<i8>((*this).base.first, (*this).base.second) } else { 0 }
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) { Self::str_(ret, this); }
}

#[inline]
pub unsafe fn regex_search_char_traits_i8_a955(
    __s: *const basic_string<i8>,
    __m: *mut match_results<__wrap_iter<*const i8>>,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    let mut mc = match_results::<*const i8>::__Cr_new_2ab3a();
    let _mc = rt::guard(&raw mut mc);
    let r = regex::__search_allocator_csub_match(
        __e,
        <basic_string<i8>>::__Cr_data_const_40dc9(__s),
        <basic_string<i8>>::__Cr_data_const_40dc9(__s).add(<basic_string<i8>>::__Cr_size_const_a6eef(__s)),
        &raw mut mc,
        __flags,
    );
    match_results::<__wrap_iter<*const i8>>::__assign_const_i8_ptr_b80f(
        __m,
        <basic_string<i8>>::__Cr_begin_const_a7072(__s),
        <basic_string<i8>>::__Cr_end_const_83253(__s),
        &raw const mc,
        op_and(__flags, __no_update_pos_) != 0,
    );
    r
}
