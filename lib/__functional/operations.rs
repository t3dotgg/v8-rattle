// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_usize {
    pub _empty: u8,
}

impl equal_to_usize {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_38365(self, __x: usize, __y: usize) -> bool { __x == __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct not_equal_to {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_string {
    pub _empty: u8,
}

impl less_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_less_string_ref_d7e1e(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less {
    pub _empty: u8,
}
