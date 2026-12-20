// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/ranges_operations.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less {
    pub _empty: u8,
}

impl less {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __t: i32, __u: i32) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_i32_i32_ref(self, __t: i32, __u: i32) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_i32_i32(self, __t: i32, __u: i32) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_isize_ref_isize_ref(self, __t: isize, __u: isize) -> bool { __t < __u }
}
