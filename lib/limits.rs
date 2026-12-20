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
pub struct numeric_limits_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numeric_limits_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct numeric_limits_rtf80 {
    pub _empty: u8,
}

impl numeric_limits_f64 {
    pub const max_digits10: i32 = __libcpp_numeric_limits_f64_1::max_digits10;
}

pub static numeric_limits_f64_max_digits10_: rt::Const<i32> = rt::Const::new(numeric_limits_f64::max_digits10);

impl numeric_limits_f32 {
    pub const max_digits10: i32 = __libcpp_numeric_limits_f32_1::max_digits10;
}

pub static numeric_limits_f32_max_digits10_: rt::Const<i32> = rt::Const::new(numeric_limits_f32::max_digits10);

impl numeric_limits_rtf80 {
    pub const max_digits10: i32 = __libcpp_numeric_limits_rtf80_1::max_digits10;
}

pub static numeric_limits_rtf80_max_digits10_: rt::Const<i32> = rt::Const::new(numeric_limits_rtf80::max_digits10);
