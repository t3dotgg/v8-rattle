// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/sstream

use crate::lib::sstream::{basic_stringbuf, basic_stringstream};
use crate::lib::string::basic_string;

impl basic_stringbuf {
    #[inline]
    pub unsafe fn str_with_s_move(this: *mut Self, __s: *mut basic_string<i8>) {
        <basic_string<i8>>::assign_move(&raw mut (*this).__str, __s);
        Self::__init_buf_ptrs(this);
    }
}

impl basic_stringstream {
    #[inline]
    pub unsafe fn str_with_s(this: *mut Self, __s: *mut basic_string<i8>) {
        basic_stringbuf::str_with_s_move(&raw mut (*this).__sb, __s);
    }
}
