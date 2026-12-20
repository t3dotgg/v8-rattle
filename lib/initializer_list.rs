// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::interpreter::bytecode_operands::OperandScale;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_const_i8_ptr {
    pub __begin_: *const *const i8,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_string {
    pub __begin_: *const string,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_string_view {
    pub __begin_: *const string_view,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_OperandScale {
    pub __begin_: *const OperandScale,
    pub __size_: usize,
}

impl initializer_list_string {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_const_i8_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *const i8 { self.__begin_ }
}

impl initializer_list_string {
    #[inline]
    pub unsafe fn begin(self) -> *const string { self.__begin_ }
}

impl initializer_list_OperandScale {
    #[inline]
    pub unsafe fn begin(self) -> *const OperandScale { self.__begin_ }
}

impl initializer_list_const_i8_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *const i8 { self.__begin_.add(self.__size_) }
}

impl initializer_list_string {
    #[inline]
    pub unsafe fn end(self) -> *const string { self.__begin_.add(self.__size_) }
}

impl initializer_list_OperandScale {
    #[inline]
    pub unsafe fn end(self) -> *const OperandScale { self.__begin_.add(self.__size_) }
}
