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

use crate::experimental::redline::copies::lib::__vector::vector::vector_Statement_ptr;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::experimental::redline::fast::ast::{Identifier, Statement};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Identifier_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_string_view {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_vector_Statement_ptr_ptr {
    pub _empty: u8,
}

impl equal_to_const_Identifier_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Identifier, __y: *const Identifier) -> bool { __x == __y }
}

impl equal_to_Statement_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut Statement, __y: *mut Statement) -> bool { __x == __y }
}

impl equal_to_string_view {
    #[inline]
    pub unsafe fn call(self, __x: string_view, __y: string_view) -> bool { op_eq_i8_char_traits_i8_1(__x, __y) }
}

impl equal_to_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut vector_Statement_ptr, __y: *mut vector_Statement_ptr) -> bool { __x == __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Entry {
    pub _empty: u8,
}

impl less_Entry {
    #[inline]
    pub unsafe fn call(self, __x: RarityState_Entry, __y: RarityState_Entry) -> bool { __x.op_lt(__y) }
}
