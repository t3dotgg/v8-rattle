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

use crate::lib::string::{__concatenate_strings, string};
use crate::lib::string_view::string_view;

#[inline]
pub unsafe fn add(ret: *mut string, __lhs: i8, __rhs: *const string) {
    __concatenate_strings(
        ret,
        string::get_allocator(__rhs),
        string_view::with_value(&raw const __lhs, 1),
        string::to_basic_string_view(__rhs),
    );
}
