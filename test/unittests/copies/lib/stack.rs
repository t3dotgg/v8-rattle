// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/stack

use crate::lib::stack::StackI32SmallVector;
use crate::src::base::small_vector::SmallVector;

impl StackI32SmallVector {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).c = rt::zeroed!(SmallVector<i32, 2>);
        <SmallVector<i32, 2>>::construct_2(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn pop_i32(this: *mut Self) { <SmallVector<i32, 2>>::pop_back(&raw mut (*this).c, 1); }
}

impl rt::Destroy for StackI32SmallVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackI32SmallVector) { StackI32SmallVector::destroy::<0, 0>(this) }
}
