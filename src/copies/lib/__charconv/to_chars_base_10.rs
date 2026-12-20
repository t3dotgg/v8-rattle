// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/to_chars_base_10.h

use crate::lib::__charconv::to_chars_base_10::{__itoa___append2_i8_ptr_u32_ff1a4, __itoa___append8_i8_ptr_u32_3324e};

pub unsafe fn __append10_u32(__first: *mut i8, __value: u32) -> *mut i8 {
    __itoa___append8_i8_ptr_u32_3324e(
        __itoa___append2_i8_ptr_u32_ff1a4(__first, __value / 100000000),
        __value % 100000000,
    )
}

pub unsafe fn __append10_usize(__first: *mut i8, __value: usize) -> *mut i8 {
    __itoa___append8_i8_ptr_u32_3324e(
        __itoa___append2_i8_ptr_u32_ff1a4(__first, (__value / 100000000) as u32),
        (__value % 100000000) as u32,
    )
}
