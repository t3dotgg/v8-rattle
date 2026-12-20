// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string_view

use crate::lib::string_view::wstring_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u32string_view {
    pub __data_: *const u32,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct u8string_view {
    pub __data_: *const u8,
    pub __size_: usize,
}

impl u32string_view {
    // [string.view.capacity], capacity
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl u8string_view {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl wstring_view {
    #[inline]
    pub unsafe fn __Cr_size_const_926c0(self) -> usize { self.__size_ }
}

impl u32string_view {
    #[inline]
    pub unsafe fn data(self) -> *const u32 { self.__data_ }
}

impl u8string_view {
    #[inline]
    pub unsafe fn data(self) -> *const u8 { self.__data_ }
}

impl wstring_view {
    #[inline]
    pub unsafe fn __Cr_data_const_8f326(self) -> *const i32 { self.__data_ }
}
