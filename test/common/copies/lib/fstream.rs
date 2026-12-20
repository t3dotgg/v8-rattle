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

use crate::lib::__filesystem::path::path;
use crate::lib::fstream::{filebuf, ifstream, ofstream};

impl ifstream {
    #[inline]
    pub unsafe fn ctor_path_void(this: *mut Self, __p: *const path, __mode: u32) {
        Self::ctor(this, path::c_str(__p), __mode);
    }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { filebuf::is_open(&raw const (*this).__sb_) }
}

impl ofstream {
    #[inline]
    pub unsafe fn open_path_ref(this: *mut Self, __p: *const path, __mode: u32) {
        Self::open(this, path::c_str(__p), __mode);
    }
}
