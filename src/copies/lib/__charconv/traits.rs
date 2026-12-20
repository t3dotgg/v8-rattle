// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__charconv/traits.h

use crate::lib::__charconv::to_chars_base_10::{
    __itoa___base_10_u32_i8_ptr_u32_e7634, __itoa___base_10_u64_i8_ptr_usize_a4b29,
};
use crate::lib::__charconv::traits::{__traits_base_u32, __traits_base_usize};

impl __traits_base_u32 {
    #[inline]
    pub unsafe fn __itoa___convert_i8_ptr_u32_7dcd2(__p: *mut i8, __v: u32) -> *mut i8 {
        __itoa___base_10_u32_i8_ptr_u32_e7634(__p, __v)
    }
}

impl __traits_base_usize {
    #[inline]
    pub unsafe fn __itoa___convert_i8_ptr_usize_74adf(__p: *mut i8, __v: usize) -> *mut i8 {
        __itoa___base_10_u64_i8_ptr_usize_a4b29(__p, __v)
    }
}
