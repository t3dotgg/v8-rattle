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

use crate::lib::stack::stack;
use crate::src::base::small_vector::SmallVector;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;

impl stack<i32, SmallVector<i32, 2>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).c = rt::zeroed!(SmallVector<i32, 2>);
        <SmallVector<i32, 2>>::construct::<{ INLINE_SIZE_2 }>(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) { <SmallVector<i32, 2>>::pop_back(&raw mut (*this).c, 1); }
}

impl rt::Destroy for stack<i32, SmallVector<i32, 2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<i32, SmallVector<i32, 2>>) {
        stack::<i32, SmallVector<i32, 2>>::destroy::<0, 0>(this)
    }
}
