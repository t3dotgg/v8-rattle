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
pub struct __libcpp_numeric_limits_f32_1 {
    pub _empty: u8,
}

impl __libcpp_numeric_limits_f32_1 {
    pub const digits: i32 = 24;

    pub const max_digits10: i32 = (2 + Self::digits as isize * 30103 / 100000) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __libcpp_numeric_limits_f64_1 {
    pub _empty: u8,
}

impl __libcpp_numeric_limits_f64_1 {
    pub const digits: i32 = 53;

    pub const max_digits10: i32 = (2 + Self::digits as isize * 30103 / 100000) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __libcpp_numeric_limits_rtf80_1 {
    pub _empty: u8,
}

impl __libcpp_numeric_limits_rtf80_1 {
    pub const digits: i32 = 64;

    pub const max_digits10: i32 = (2 + Self::digits as isize * 30103 / 100000) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numeric_limits<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl numeric_limits<f64> {
    pub const __Cr_max_digits10_fc474: i32 = __libcpp_numeric_limits_f64_1::max_digits10;
}

pub static numeric_limits_f64_max_digits10_: rt::Const<i32> =
    rt::Const::new(numeric_limits::<f64>::__Cr_max_digits10_fc474);

impl numeric_limits<f32> {
    pub const __Cr_max_digits10_7badc: i32 = __libcpp_numeric_limits_f32_1::max_digits10;
}

pub static numeric_limits_f32_max_digits10_: rt::Const<i32> =
    rt::Const::new(numeric_limits::<f32>::__Cr_max_digits10_7badc);

impl numeric_limits<rt::f80> {
    pub const __Cr_max_digits10_17ed0: i32 = __libcpp_numeric_limits_rtf80_1::max_digits10;
}

pub static numeric_limits_rtf80_max_digits10_: rt::Const<i32> =
    rt::Const::new(numeric_limits::<rt::f80>::__Cr_max_digits10_17ed0);
