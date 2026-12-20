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

impl basic_stringstream {
    #[inline]
    pub unsafe fn str_mut(ret: *mut basic_string<i8>, this: *mut Self) {
        basic_stringbuf::str_mut(ret, &raw mut (*this).__sb);
    }
}
