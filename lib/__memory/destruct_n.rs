//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destruct_n.h

use crate::lib::__type_traits::integral_constant::integral_constant;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __destruct_n {
    pub __size_: usize,
}

impl __destruct_n {
    #[inline]
    pub unsafe fn __incr(this: *mut Self, p1: integral_constant<bool>) {
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_e0045(__s: usize) -> Self { Self { __size_: __s } }

    #[inline]
    pub unsafe fn __Cr_new_usize_2d51b(__s: usize) -> Self { Self { __size_: __s } }
}
