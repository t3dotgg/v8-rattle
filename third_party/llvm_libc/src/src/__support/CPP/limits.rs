//===-- A self contained equivalent of <limits> ----------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/limits.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numeric_limits_impl {
    pub _empty: u8,
}

impl numeric_limits_impl {
    pub const IS_SIGNED: bool = false;

    pub const DIGITS: i32 = (8 * size_of::<usize>() - Self::IS_SIGNED as usize) as i32;

    #[inline]
    pub unsafe fn min() -> usize { 0 }

    #[inline]
    pub unsafe fn max() -> usize { !0i32 as usize }
}
