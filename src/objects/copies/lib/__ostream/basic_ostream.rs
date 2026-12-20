//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::fstream::ofstream;

pub unsafe fn op_shl_ofstream_const_i8_ptr_0(__os: *mut ofstream, __x: *const i8) -> *mut ofstream {
    op_shl_char_traits_i8_i8_ptr(__os as *mut ostream, __x);
    __os
}
