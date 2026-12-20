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
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_BigO {
    pub __begin_: *const BigO,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_isize {
    pub __begin_: *const isize,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_string_ptr {
    pub __begin_: *const *mut string,
    pub __size_: usize,
}

impl initializer_list_BigO {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_isize {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_BigO {
    #[inline]
    pub unsafe fn begin(self) -> *const BigO { self.__begin_ }
}

impl initializer_list_isize {
    #[inline]
    pub unsafe fn begin(self) -> *const isize { self.__begin_ }
}

impl initializer_list_string_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut string { self.__begin_ }
}

impl initializer_list_BigO {
    #[inline]
    pub unsafe fn end(self) -> *const BigO { self.__begin_.add(self.__size_) }
}

impl initializer_list_isize {
    #[inline]
    pub unsafe fn end(self) -> *const isize { self.__begin_.add(self.__size_) }
}

impl initializer_list_string_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut string { self.__begin_.add(self.__size_) }
}
