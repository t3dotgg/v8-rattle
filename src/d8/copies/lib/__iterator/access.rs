// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::vector::base_Vector_02473;

#[inline]
pub unsafe fn begin_Vector_u8(__c: base_Vector_02473<u8>) -> *mut u8 {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end_span_const_u8(__c: __Cr_span_af3c9<u8, *const u8>) -> __wrap_iter<*const u8> {
    // --------
    __c.__Cr_end_const_2c54d()
}

#[inline]
pub unsafe fn end_span_u8(__c: __Cr_span_af3c9<u8, *mut u8>) -> __wrap_iter<*mut u8> {
    // --------
    __c.__Cr_end_const_0c91f()
}

#[inline]
pub unsafe fn end_Vector_u8(__c: base_Vector_02473<u8>) -> *mut u8 {
    // --------
    __c.end()
}
