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

use crate::lib::string::{__concatenate_strings_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8(ret: *mut string, __lhs: i8, __rhs: *const string) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        string::get_allocator(__rhs),
        string_view::new_i8_ptr_usize(&raw const __lhs, 1),
        string::to_string_view(__rhs),
    );
}
