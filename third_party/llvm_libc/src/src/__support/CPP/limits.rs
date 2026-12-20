//===-- A self contained equivalent of <limits> ----------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/CPP/limits.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numeric_limits_impl_usize_1 {
    pub _empty: u8,
}

impl numeric_limits_impl_usize_1 {
    pub const is_signed: bool = false;

    pub const digits: i32 = (8 * size_of::<usize>() - Self::is_signed as usize) as i32;

    #[inline]
    pub unsafe fn min() -> usize { 0 }

    #[inline]
    pub unsafe fn max() -> usize { !0i32 as usize }
}
