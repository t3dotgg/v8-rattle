//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::lib::__functional::hash::__Cr___hash_impl_caa6d;

impl __Cr___hash_impl_caa6d<isize> {
    #[inline]
    pub unsafe fn call_isize(self, __v: isize) -> usize { __v as usize }
}
