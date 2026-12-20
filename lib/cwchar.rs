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

use crate::imports::{wcslen, wmemchr, wmemcmp};

#[inline]
pub unsafe fn __Cr___constexpr_wcslen_i32_ptr_d0ccd(__str: *const i32) -> usize { wcslen(__str) }

#[inline]
pub unsafe fn __Cr___constexpr_wcslen_i32_ptr_b79f3(__str: *const i32) -> usize { wcslen(__str) }

#[inline]
pub unsafe fn __constexpr_wmemcmp(__lhs: *const i32, __rhs: *const i32, __count: usize) -> i32 {
    wmemcmp(__lhs, __rhs, __count)
}

#[inline]
pub unsafe fn __constexpr_wmemchr_i32_ptr(__str: *const i32, __value: i32, __count: usize) -> *const i32 {
    let value_buffer: i32 = (&raw const __value).read_unaligned();
    wmemchr(__str, value_buffer, __count)
}

#[inline]
pub unsafe fn __constexpr_wmemchr<_Tp: Copy>(__str: *const _Tp, mut __value: _Tp, __count: usize) -> *const _Tp {
    let value_buffer: i32 = (&raw mut __value as *const i32).read_unaligned();
    wmemchr(__str as *const i32, value_buffer, __count) as *const _Tp
}
