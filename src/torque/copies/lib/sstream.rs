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

use crate::lib::sstream::{stringbuf, stringstream};
use crate::lib::string::string;

impl stringbuf {
    #[inline]
    pub unsafe fn str_with_string(this: *mut Self, __s: *mut string) {
        string::assign_move(&raw mut (*this).__str, __s);
        Self::__init_buf_ptrs(this);
    }
}

impl stringstream {
    #[inline]
    pub unsafe fn str_with_string(this: *mut Self, __s: *mut string) {
        stringbuf::str_with_string(&raw mut (*this).__sb, __s);
    }
}
