// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_arg.h

use crate::lib::__format::format_arg::__basic_format_arg_value_format_context;

impl __basic_format_arg_value_format_context {
    #[inline]
    pub unsafe fn new_i8_ptr(__value: *const i8) -> Self {
        let mut this = Self { __i128_: 0 };
        *this.__const_char_type_ptr_() = __value;
        this
    }
}
