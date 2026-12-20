//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct false_type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct true_type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integral_constant_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integral_constant_i32_8 {
    pub _empty: u8,
}

impl true_type {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_2a3e1(self) -> bool { true }
}
