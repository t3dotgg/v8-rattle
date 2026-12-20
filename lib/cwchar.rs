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
use crate::lib::algorithm::{ConstexprWmemchr, ConstexprWmemchrI32};
use crate::src::common::globals::SpeculationMode;
#[cfg(feature = "v8")]
use crate::src::copies::lib::cwchar;

#[inline]
pub unsafe fn __constexpr_wcslen(__str: *const i32) -> usize { wcslen(__str) }

#[inline]
pub unsafe fn __constexpr_wcslen_2(__str: *const i32) -> usize { wcslen(__str) }

#[inline]
pub unsafe fn __constexpr_wmemcmp(__lhs: *const i32, __rhs: *const i32, __count: usize) -> i32 {
    wmemcmp(__lhs, __rhs, __count)
}

#[inline]
pub unsafe fn __constexpr_wmemchr_i32(__str: *const i32, __value: i32, __count: usize) -> *const i32 {
    let value_buffer: i32 = (&raw const __value).read_unaligned();
    wmemchr(__str, value_buffer, __count)
}

#[inline]
pub unsafe fn __constexpr_wmemchr<_Tp: Copy>(__str: *const _Tp, mut __value: _Tp, __count: usize) -> *const _Tp {
    let value_buffer: i32 = (&raw mut __value as *const i32).read_unaligned();
    wmemchr(__str as *const i32, value_buffer, __count) as *const _Tp
}

impl ConstexprWmemchr<i32> for *const i32 {
    #[inline(always)]
    unsafe fn __constexpr_wmemchr(__str: Self, __value: i32, __count: usize) -> Self {
        __constexpr_wmemchr_i32(__str, __value, __count)
    }
}

impl ConstexprWmemchr<u32> for *const u32 {
    #[inline(always)]
    unsafe fn __constexpr_wmemchr(__str: Self, __value: u32, __count: usize) -> Self {
        __constexpr_wmemchr::<u32>(__str, __value, __count)
    }
}

rt::forward!(*const SpeculationMode as ConstexprWmemchr<SpeculationMode>: __constexpr_wmemchr(__str: Self, __value: SpeculationMode, __count: usize) -> Self = __constexpr_wmemchr::<SpeculationMode>);
#[cfg(feature = "v8")]
rt::forward!(*mut i32 as ConstexprWmemchrI32<i32>: __constexpr_wmemchr(__str: Self, __value: i32, __count: usize) -> Self = cwchar::__constexpr_wmemchr);
#[cfg(feature = "redline")]
rt::forward!(*mut u32 as ConstexprWmemchrI32<u32>: __constexpr_wmemchr(__str: Self, __value: u32, __count: usize) -> Self = crate::experimental::redline::copies::lib::cwchar::__constexpr_wmemchr);
