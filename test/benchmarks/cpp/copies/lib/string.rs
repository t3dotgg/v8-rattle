// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{__concatenate_strings_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::basic_string_view;

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8(ret: *mut string, __lhs: i8, __rhs: *const string) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        string::get_allocator(__rhs),
        basic_string_view::<i8, char_traits_i8>::new_T(&raw const __lhs, 1),
        string::to_string_view(__rhs),
    );
}
