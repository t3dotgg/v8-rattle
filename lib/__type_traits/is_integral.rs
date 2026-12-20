//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/is_integral.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct is_integral_u16 {
    pub _empty: u8,
}
