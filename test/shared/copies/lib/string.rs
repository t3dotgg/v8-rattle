//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h, third_party/libc++/src/include/string

use crate::lib::iterator::{__wrap_iter, reverse_iterator};
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn __constexpr_memchr(__str: *mut i8, __value: i8, __count: usize) -> *mut i8 {
    let value_buffer: i8 = (&raw const __value).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *mut i8
}

impl basic_string<i8> {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut i8>> {
        reverse_iterator::<__wrap_iter<*mut i8>>::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<__wrap_iter<*mut i8>> {
        reverse_iterator::<__wrap_iter<*mut i8>>::new(Self::begin(this))
    }
}
