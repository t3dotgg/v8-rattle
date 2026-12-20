// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/cwchar

use crate::imports::wmemchr;
use crate::src::common::globals::SpeculationMode;

#[inline]
pub unsafe fn __constexpr_wmemchr_7c92(
    __str: *const SpeculationMode,
    mut __value: SpeculationMode,
    __count: usize,
) -> *const SpeculationMode {
    let value_buffer: i32 = (&raw mut __value as *const i32).read_unaligned();
    wmemchr(__str as *const i32, value_buffer, __count) as *const SpeculationMode
}

#[inline]
pub unsafe fn __constexpr_wmemchr_i32_i32(__str: *mut i32, __value: i32, __count: usize) -> *mut i32 {
    let value_buffer: i32 = (&raw const __value).read_unaligned();
    wmemchr(__str, value_buffer, __count)
}
