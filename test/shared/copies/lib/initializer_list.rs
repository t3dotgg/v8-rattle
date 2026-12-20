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

use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::initializer_list::{initializer_list_ValueType, initializer_list_bool, initializer_list_u8};
use crate::src::wasm::value_type::ValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_vector_u16 {
    pub __begin_: *const __Cr_vector_u16_afb8d,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_u16 {
    pub __begin_: *const u16,
    pub __size_: usize,
}

impl initializer_list_ValueType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<ValueType>(), __size_: 0 } }
}

impl initializer_list_vector_u16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_u8 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_u16 {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_vector_u16 {
    #[inline]
    pub unsafe fn begin(self) -> *const __Cr_vector_u16_afb8d { self.__begin_ }
}

impl initializer_list_u16 {
    #[inline]
    pub unsafe fn begin(self) -> *const u16 { self.__begin_ }
}

impl initializer_list_bool {
    #[inline]
    pub unsafe fn end(self) -> *const bool { self.__begin_.add(self.__size_) }
}

impl initializer_list_vector_u16 {
    #[inline]
    pub unsafe fn end(self) -> *const __Cr_vector_u16_afb8d { self.__begin_.add(self.__size_) }
}

impl initializer_list_u16 {
    #[inline]
    pub unsafe fn end(self) -> *const u16 { self.__begin_.add(self.__size_) }
}
