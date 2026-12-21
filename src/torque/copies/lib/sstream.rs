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
use rt::{Place as _, Ptr, Text as _};

impl stringbuf {
    #[inline]
    pub unsafe fn str_with_string(&self, __s: Ptr<string>) {
        self.__str.assign_move(__s);
        self.__init_buf_ptrs();
    }
}

impl stringstream {
    #[inline]
    pub unsafe fn str_with_string(&self, __s: Ptr<string>) { self.__sb.str_with_string(__s); }
}
