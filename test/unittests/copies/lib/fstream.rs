// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/fstream

use crate::lib::filesystem::path;
use crate::lib::fstream::{filebuf, ifstream, ofstream};

impl ifstream {
    #[inline]
    pub unsafe fn rdbuf(this: *const Self) -> *mut filebuf { &raw const (*this).__sb as *mut filebuf }
}

impl ofstream {
    #[inline]
    pub unsafe fn construct_with_path(this: *mut Self, __p: *const path, __mode: u32) {
        Self::construct_with_c_str(this, path::c_str(__p), __mode);
    }
}
