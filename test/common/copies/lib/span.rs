// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};

impl span_const_i8 {
    #[inline]
    pub unsafe fn op_index(self, __idx: usize) -> *const i8 {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data_.add(__idx)
    }
}

impl span_const_u8 {
    #[inline]
    pub unsafe fn back(self) -> *const u8 {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data_.add(self.size().wrapping_sub(1))
    }
}
