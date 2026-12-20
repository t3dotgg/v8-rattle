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

use crate::lib::streambuf::{StreambufVtable, streambuf};

impl streambuf {
    #[inline]
    pub unsafe fn sgetn(this: *mut Self, __s: *mut i8, __n: isize) -> isize {
        ((**(this as *const *const StreambufVtable)).xsgetn)(this, __s, __n)
    }
}

pub static STREAMBUF_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"NSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE"));
