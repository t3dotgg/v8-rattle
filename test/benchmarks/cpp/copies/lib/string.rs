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
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn add(ret: Ptr<string>, mut __lhs: i8, __rhs: Ptr<string>) {
    __concatenate_strings(
        ret,
        __rhs.get_allocator(),
        string_view::with_value(__lhs.p(), 1),
        __rhs.to_basic_string_view(),
    );
}
