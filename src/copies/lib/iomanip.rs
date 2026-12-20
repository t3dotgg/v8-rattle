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
use crate::lib::__ostream::put_character_sequence::__Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::iomanip::__iom_t5;
use crate::lib::ios::ios_base;
use crate::lib::string::string;

#[inline]
pub unsafe fn op_shl_i8_char_traits_i8(__os: *mut ostream, __x: __iom_t5) -> *mut ostream {
    ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(__os, -3), __x.__n_ as isize);
    __os
}

pub unsafe fn __quoted_output_i8_char_traits_i8(
    __os: *mut ostream,
    mut __first: *const i8,
    __last: *const i8,
    __delim: i8,
    __escape: i8,
) -> *mut ostream {
    let mut str_ = rt::room!(string);
    string::ctor(&raw mut str_);
    let ___str = rt::guard(&raw mut str_);
    string::push_back(&raw mut str_, __delim);
    while __first != __last {
        if char_traits_i8::__Cr_eq_i8_i8_c43fb(*__first, __escape)
            || char_traits_i8::__Cr_eq_i8_i8_c43fb(*__first, __delim)
        {
            string::push_back(&raw mut str_, __escape);
        }
        string::push_back(&raw mut str_, *__first);
        __first = __first.add(1);
    }
    string::push_back(&raw mut str_, __delim);
    __Cr___put_character_sequence_i8_char_traits_i8_ostream_ref_i8_ptr_usize_30_d3f99(
        __os,
        string::data(&raw mut str_),
        string::size(&raw const str_),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __quoted_output_proxy_i8_void {
    pub __first_: *const i8,
    pub __last_: *const i8,
    pub __delim_: i8,
    pub __escape_: i8,
}

impl __quoted_output_proxy_i8_void {
    #[inline]
    pub unsafe fn new(__f: *const i8, __l: *const i8, __d: i8, __e: i8) -> Self {
        Self { __first_: __f, __last_: __l, __delim_: __d, __escape_: __e }
    }
}

#[inline]
pub unsafe fn op_shl_char_traits_i8_0(__os: *mut ostream, __p: *const __quoted_output_proxy_i8_void) -> *mut ostream {
    __quoted_output_i8_char_traits_i8(__os, (*__p).__first_, (*__p).__last_, (*__p).__delim_, (*__p).__escape_)
}

pub unsafe fn quoted_i8(__s: *const i8, __delim: i8, __escape: i8) -> __quoted_output_proxy_i8_void {
    let mut end = __s;
    while *end != 0 {
        end = end.add(1);
    }
    __quoted_output_proxy_i8_void::new(__s, end, __delim, __escape)
}
