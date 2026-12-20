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
use crate::lib::string::basic_string;

impl stringbuf {
    #[inline]
    pub unsafe fn __Cr_str__string_ref_2a914(this: *mut Self, __s: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).__str_, __s);
        Self::__init_buf_ptrs(this);
    }
}

impl stringstream {
    #[inline]
    pub unsafe fn str__string_ref(this: *mut Self, __s: *mut basic_string<i8>) {
        stringbuf::__Cr_str__string_ref_2a914(&raw mut (*this).__sb_, __s);
    }
}
