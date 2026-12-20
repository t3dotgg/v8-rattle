// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort_87ddb;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_usize_34 {
    pub __elems_: [usize; 34],
}

impl array_usize_34 {
    // capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { 34 }

    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const usize {
        rt::check!(
            __n < 34,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const usize).add(__n)
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut usize { &raw mut (*this).__elems_ as *mut usize }
}
