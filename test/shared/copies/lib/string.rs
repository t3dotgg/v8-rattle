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

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::basic_string;

impl basic_string<i8> {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut i8>> {
        reverse_iterator::<__wrap_iter<*mut i8>>::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut i8>> {
        reverse_iterator::<__wrap_iter<*mut i8>>::new(Self::__Cr_begin_97e26(this))
    }
}
