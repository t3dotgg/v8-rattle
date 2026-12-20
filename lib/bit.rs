// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__bit/bit_cast.h, third_party/libc++/src/include/__bit/bit_ceil.h, third_party/libc++/src/include/__bit/bit_log2.h, third_party/libc++/src/include/__bit/blsr.h, third_party/libc++/src/include/__bit/countl.h, third_party/libc++/src/include/__bit/countr.h, third_party/libc++/src/include/__bit/invert_if.h, third_party/libc++/src/include/__bit/popcount.h, third_party/libc++/src/include/__bit/rotate.h

#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::bit::__popcount;
#[cfg(feature = "v8")]
use crate::src::copies::lib::bit;
#[cfg(feature = "v8")]
use crate::src::copies::lib::bit::{
    __bit_ceil_u32, __bit_ceil_u8, __bit_ceil_usize, __invert_if_invert, __invert_if_no_invert, __popcount_u32,
};

#[inline]
pub unsafe fn bit_cast<_FromType: Copy, _ToType: Copy>(__from: *const _FromType) -> _ToType { rt::bit_cast(*__from) }

#[inline]
pub unsafe fn bit_cast_2<_ToType: Copy>(__from: *const _ToType) -> _ToType { *__from }

pub trait BitCeil: Sized {
    unsafe fn __bit_ceil(__t: Self) -> Self;
}

#[cfg(feature = "v8")]
impl BitCeil for u8 {
    #[inline(always)]
    unsafe fn __bit_ceil(__t: Self) -> Self { __bit_ceil_u8(__t) }
}

#[cfg(feature = "v8")]
impl BitCeil for u32 {
    #[inline(always)]
    unsafe fn __bit_ceil(__t: Self) -> Self { __bit_ceil_u32(__t) }
}

#[cfg(feature = "v8")]
impl BitCeil for usize {
    #[inline(always)]
    unsafe fn __bit_ceil(__t: Self) -> Self { __bit_ceil_usize(__t) }
}

#[inline]
pub unsafe fn bit_ceil<_Tp: Copy>(__t: _Tp) -> _Tp
where
    _Tp: BitCeil,
{
    <_Tp as BitCeil>::__bit_ceil(__t)
}

#[inline]
pub unsafe fn __bit_log2(__t: usize) -> usize { (64i32 - 1).wrapping_sub(__countl_zero(__t)) as usize }

#[inline]
pub unsafe fn __libcpp_blsr(__x: usize) -> usize { __x ^ (__x & __x.wrapping_neg()) }

pub trait CountlZero: Sized {
    unsafe fn __countl_zero(__t: Self) -> i32;
}

#[inline]
pub unsafe fn __countl_zero_u32(__t: u32) -> i32 { __t.leading_zeros() as i32 }

#[inline]
pub unsafe fn __countl_zero(__t: usize) -> i32 { __t.leading_zeros() as i32 }

#[cfg(feature = "v8")]
impl CountlZero for u8 {
    #[inline(always)]
    unsafe fn __countl_zero(__t: Self) -> i32 { bit::__countl_zero(__t) }
}

impl CountlZero for u32 {
    #[inline(always)]
    unsafe fn __countl_zero(__t: Self) -> i32 { __countl_zero_u32(__t) }
}

impl CountlZero for usize {
    #[inline(always)]
    unsafe fn __countl_zero(__t: Self) -> i32 { __countl_zero(__t) }
}

#[inline]
pub unsafe fn countl_zero<_Tp: Copy>(__t: _Tp) -> i32
where
    _Tp: CountlZero,
{
    <_Tp as CountlZero>::__countl_zero(__t)
}

#[inline]
pub unsafe fn __countr_zero_u32(__t: u32) -> i32 { __t.trailing_zeros() as i32 }

pub trait CountrZero: Sized {
    unsafe fn __countr_zero(__t: Self) -> i32;
}

#[inline]
pub unsafe fn __countr_zero(__t: usize) -> i32 { __t.trailing_zeros() as i32 }

impl CountrZero for u32 {
    #[inline(always)]
    unsafe fn __countr_zero(__t: Self) -> i32 { __countr_zero_u32(__t) }
}

impl CountrZero for usize {
    #[inline(always)]
    unsafe fn __countr_zero(__t: Self) -> i32 { __countr_zero(__t) }
}

#[inline]
pub unsafe fn countr_zero<_Tp: Copy>(__t: _Tp) -> i32
where
    _Tp: CountrZero,
{
    <_Tp as CountrZero>::__countr_zero(__t)
}

pub trait InvertIf<const INVERT: bool>: Sized {
    unsafe fn __invert_if(__v: usize) -> usize;
}

#[cfg(feature = "v8")]
impl InvertIf<false> for usize {
    #[inline(always)]
    unsafe fn __invert_if(__v: Self) -> Self { __invert_if_no_invert(__v) }
}

#[cfg(feature = "v8")]
impl InvertIf<true> for usize {
    #[inline(always)]
    unsafe fn __invert_if(__v: Self) -> Self { __invert_if_invert(__v) }
}

pub trait Popcount: Sized {
    unsafe fn __popcount(__t: Self) -> i32;
}

#[cfg(feature = "redline")]
impl Popcount for u8 {
    #[inline(always)]
    unsafe fn __popcount(__t: Self) -> i32 { __popcount(__t) }
}

#[cfg(feature = "v8")]
impl Popcount for u32 {
    #[inline(always)]
    unsafe fn __popcount(__t: Self) -> i32 { __popcount_u32(__t) }
}

#[inline]
pub unsafe fn popcount<_Tp: Copy>(__t: _Tp) -> i32
where
    _Tp: Popcount,
{
    <_Tp as Popcount>::__popcount(__t)
}

#[inline]
pub unsafe fn rotr_u32(__t: u32, __cnt: i32) -> u32 {
    let n: i32 = 32;
    let r = __cnt % n;
    if r == 0 {
        return __t;
    }
    if r > 0 {
        return (__t >> r) | (__t << (n - r));
    }
    (__t << -r) | __t.wrapping_shr((n + r) as u32)
}

#[inline]
pub unsafe fn rotr_usize(__t: usize, __cnt: i32) -> usize {
    let n: i32 = 64;
    let r = __cnt % n;
    if r == 0 {
        return __t;
    }
    if r > 0 {
        return (__t >> r) | (__t << (n - r));
    }
    (__t << -r) | __t.wrapping_shr((n + r) as u32)
}
