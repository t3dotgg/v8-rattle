// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/streambuf

use crate::lib::streambuf::{BasicStreambufVtable, basic_streambuf};

impl basic_streambuf {
    #[inline]
    pub unsafe fn sgetn(this: *mut Self, __s: *mut i8, __n: isize) -> isize {
        ((**(this as *const *const BasicStreambufVtable)).xsgetn)(this, __s, __n)
    }
}

pub static BASIC_STREAMBUF_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"NSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE"));
