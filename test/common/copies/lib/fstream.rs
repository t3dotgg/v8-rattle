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
use crate::lib::fstream::{basic_filebuf, basic_ifstream, basic_ofstream};

impl basic_ifstream {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __p: *const path, __mode: u32) {
        Self::construct_with_s(this, path::c_str(__p), __mode);
    }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { basic_filebuf::is_open(&raw const (*this).__sb) }
}

impl basic_ofstream {
    #[inline]
    pub unsafe fn open(this: *mut Self, __p: *const path, __mode: u32) {
        Self::open_str(this, path::c_str(__p), __mode);
    }
}
