// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/iomanip

use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::iomanip::__iom_t5;
use crate::lib::ios::ios_base;

#[inline]
pub unsafe fn op_shl_i8_char_traits_i8(__os: *mut ostream, __x: __iom_t5) -> *mut ostream {
    ios_base::precision_isize(rt::virtual_base::<ostream, ios_base>(__os, -3), __x.__n_ as isize);
    __os
}
