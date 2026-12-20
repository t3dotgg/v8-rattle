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

use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::src::copies::lib::iomanip::__quoted_output_i8_char_traits_i8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __quoted_output_proxy_i8_char_traits_i8 {
    pub __first_: *const i8,
    pub __last_: *const i8,
    pub __delim_: i8,
    pub __escape_: i8,
}

impl __quoted_output_proxy_i8_char_traits_i8 {
    #[inline]
    pub unsafe fn new(__f: *const i8, __l: *const i8, __d: i8, __e: i8) -> Self {
        Self { __first_: __f, __last_: __l, __delim_: __d, __escape_: __e }
    }
}

#[inline]
pub unsafe fn op_shl_char_traits_i8_0(
    __os: *mut ostream,
    __p: *const __quoted_output_proxy_i8_char_traits_i8,
) -> *mut ostream {
    __quoted_output_i8_char_traits_i8(__os, (*__p).__first_, (*__p).__last_, (*__p).__delim_, (*__p).__escape_)
}

pub unsafe fn quoted_i8_char_traits_i8_allocator_i8(
    __s: *const string,
    __delim: i8,
    __escape: i8,
) -> __quoted_output_proxy_i8_char_traits_i8 {
    __quoted_output_proxy_i8_char_traits_i8::new(
        string::data_const(__s),
        string::data_const(__s).add(string::size(__s)),
        __delim,
        __escape,
    )
}
