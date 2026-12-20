// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/limits

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcppNumericLimitsF32 {
    pub _empty: u8,
}

impl LibcppNumericLimitsF32 {
    pub const DIGITS: i32 = 24;

    pub const MAX_DIGITS10: i32 = (2 + Self::DIGITS as isize * 30103 / 100000) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcppNumericLimitsF64 {
    pub _empty: u8,
}

impl LibcppNumericLimitsF64 {
    pub const DIGITS: i32 = 53;

    pub const MAX_DIGITS10: i32 = (2 + Self::DIGITS as isize * 30103 / 100000) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcppNumericLimitsRtf80 {
    pub _empty: u8,
}

impl LibcppNumericLimitsRtf80 {
    pub const DIGITS: i32 = 64;

    pub const MAX_DIGITS10: i32 = (2 + Self::DIGITS as isize * 30103 / 100000) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numeric_limits<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl numeric_limits<f64> {
    pub const MAX_DIGITS10: i32 = LibcppNumericLimitsF64::MAX_DIGITS10;
}

pub static MAX_DIGITS10_F64_STATIC: rt::Const<i32> = rt::Const::new(numeric_limits::<f64>::MAX_DIGITS10);

impl numeric_limits<f32> {
    pub const MAX_DIGITS10: i32 = LibcppNumericLimitsF32::MAX_DIGITS10;
}

pub static MAX_DIGITS10_F32_STATIC: rt::Const<i32> = rt::Const::new(numeric_limits::<f32>::MAX_DIGITS10);

impl numeric_limits<rt::f80> {
    pub const MAX_DIGITS10: i32 = LibcppNumericLimitsRtf80::MAX_DIGITS10;
}

pub static MAX_DIGITS10_RTF80_STATIC: rt::Const<i32> = rt::Const::new(numeric_limits::<rt::f80>::MAX_DIGITS10);

pub trait MaxDigits10: Sized {
    unsafe fn value() -> &'static rt::Const<i32>;
}

impl MaxDigits10 for numeric_limits<f64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &MAX_DIGITS10_F64_STATIC }
}

impl MaxDigits10 for numeric_limits<f32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &MAX_DIGITS10_F32_STATIC }
}

impl MaxDigits10 for numeric_limits<rt::f80> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<i32> { &MAX_DIGITS10_RTF80_STATIC }
}
