// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/ostream_iterator.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::string::basic_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostream_iterator_string {
    pub __out_stream_: *mut ostream,
    pub __delim_: *const i8,
}

impl ostream_iterator_string {
    #[inline]
    pub unsafe fn new(__s: *mut ostream, __delimiter: *const i8) -> Self {
        Self { __out_stream_: __s, __delim_: __delimiter }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const basic_string<i8>) -> *mut Self {
        op_shl_i8_char_traits_i8_allocator_i8((*this).__out_stream_, __value);
        if !(*this).__delim_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).__out_stream_, (*this).__delim_);
        }
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}
