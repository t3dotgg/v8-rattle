//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_isize {
    pub _empty: u8,
}

impl __hash_impl_isize {
    #[inline]
    pub unsafe fn call(self, __v: isize) -> usize { __v as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_isize {
    pub _empty: u8,
}
