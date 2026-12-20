// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/to_chars_result.h

use crate::lib::__system_error::errc::errc;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct to_chars_result {
    pub ptr: *mut i8,
    pub ec: errc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __to_chars_result {
    pub __ptr: *mut i8,
    pub __ec: errc,
}

impl __to_chars_result {
    #[inline]
    pub unsafe fn __Cr_to_to_chars_result_e0ac9(this: *mut Self) -> to_chars_result {
        to_chars_result { ptr: (*this).__ptr, ec: (*this).__ec }
    }

    #[inline]
    pub unsafe fn __Cr_to_to_chars_result_72f72(this: *mut Self) -> to_chars_result {
        to_chars_result { ptr: (*this).__ptr, ec: (*this).__ec }
    }
}
