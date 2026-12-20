//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/uniform_int_distribution.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_isize {
    pub __p_: uniform_int_distribution_isize_param_type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uniform_int_distribution_isize_param_type {
    pub __a_: isize,
    pub __b_: isize,
}

impl uniform_int_distribution_isize_param_type {
    #[inline]
    pub unsafe fn new(__a: isize, __b: isize) -> Self { Self { __a_: __a, __b_: __b } }

    #[inline]
    pub unsafe fn a(self) -> isize { self.__a_ }

    #[inline]
    pub unsafe fn b(self) -> isize { self.__b_ }
}

impl uniform_int_distribution_isize {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_isize(0, isize::MAX) }

    #[inline]
    pub unsafe fn new_isize(__a: isize, __b: isize) -> Self {
        Self { __p_: uniform_int_distribution_isize_param_type::new(__a, __b) }
    }
}
