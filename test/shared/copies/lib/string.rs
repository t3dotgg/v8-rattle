// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::lib::string::string;
use crate::test_::shared::copies::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_i8_ptr;

impl string {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator___wrap_iter_i8_ptr {
        reverse_iterator___wrap_iter_i8_ptr::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator___wrap_iter_i8_ptr {
        reverse_iterator___wrap_iter_i8_ptr::new(Self::begin(this))
    }
}
