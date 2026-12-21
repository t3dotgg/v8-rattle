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
use crate::lib::algorithm::ConstexprWmemchr;
use crate::src::common::globals::SpeculationMode;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __constexpr_wcslen(__str: Ptr<i32>) -> usize { wcslen(__str.raw()) }

#[inline]
pub unsafe fn __constexpr_wcslen_2(__str: Ptr<i32>) -> usize { wcslen(__str.raw()) }

#[inline]
pub unsafe fn __constexpr_wmemcmp(__lhs: Ptr<i32>, __rhs: Ptr<i32>, __count: usize) -> i32 {
    wmemcmp(__lhs.raw(), __rhs.raw(), __count)
}

#[inline]
pub unsafe fn __constexpr_wmemchr_i32(__str: Ptr<i32>, mut __value: i32, __count: usize) -> Ptr<i32> {
    let value_buffer: i32 = __value.p().read_unaligned();
    Ptr::new(wmemchr(__str.raw(), value_buffer, __count))
}

#[inline]
pub unsafe fn __constexpr_wmemchr<_Tp: Copy>(__str: Ptr<_Tp>, mut __value: _Tp, __count: usize) -> Ptr<_Tp> {
    let value_buffer: i32 = __value.p().cast::<i32>().read_unaligned();
    Ptr::new(wmemchr(__str.raw() as *const i32, value_buffer, __count) as *mut _Tp)
}

impl ConstexprWmemchr<i32> for Ptr<i32> {
    #[inline(always)]
    unsafe fn __constexpr_wmemchr(__str: Self, __value: i32, __count: usize) -> Self {
        __constexpr_wmemchr_i32(__str, __value, __count)
    }
}

impl ConstexprWmemchr<u32> for Ptr<u32> {
    #[inline(always)]
    unsafe fn __constexpr_wmemchr(__str: Self, __value: u32, __count: usize) -> Self {
        __constexpr_wmemchr::<u32>(__str, __value, __count)
    }
}

rt::forward!(Ptr<SpeculationMode> as ConstexprWmemchr<SpeculationMode>: __constexpr_wmemchr(__str: Self, __value: SpeculationMode, __count: usize) -> Self = __constexpr_wmemchr::<SpeculationMode>);
