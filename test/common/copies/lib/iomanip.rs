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

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::iomanip::__quoted_output_proxy;
use crate::lib::string::basic_string;

pub unsafe fn quoted_i8_char_traits_i8_allocator_i8(
    __s: *const basic_string<i8>,
    __delim: i8,
    __escape: i8,
) -> __quoted_output_proxy<char_traits_i8> {
    __quoted_output_proxy::<char_traits_i8>::new(
        <basic_string<i8>>::__Cr_data_const_40dc9(__s),
        <basic_string<i8>>::__Cr_data_const_40dc9(__s).add(<basic_string<i8>>::__Cr_size_const_a6eef(__s)),
        __delim,
        __escape,
    )
}
