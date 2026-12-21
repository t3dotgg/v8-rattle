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
use rt::{Place as _, Ptr, Text as _};

impl ifstream {
    #[inline]
    pub unsafe fn rdbuf(&self) -> Ptr<filebuf> { self.__sb.p() }
}

impl ofstream {
    #[inline]
    pub unsafe fn construct_with_path(&self, __p: Ptr<path>, __mode: u32) {
        self.construct_with_c_str(__p.c_str(), __mode);
    }
}
