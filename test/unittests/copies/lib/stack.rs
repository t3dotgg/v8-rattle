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
use rt::{Place as _, Ptr, Text as _};

impl stack<i32, SmallVector<i32, 2>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.c.destroy(); }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().c = rt::zeroed!(SmallVector<i32, 2>);
        self.c.construct();
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.c.size() }

    #[inline]
    pub unsafe fn top_mut(&self) -> Ptr<i32> { self.c.back_mut() }

    #[inline]
    pub unsafe fn push(&self, __v: i32) { self.c.push_back(__v); }

    #[inline]
    pub unsafe fn pop(&self) { self.c.pop_back(1); }
}

impl rt::Destroy for stack<i32, SmallVector<i32, 2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<i32, SmallVector<i32, 2>>) { stack::<i32, SmallVector<i32, 2>>::destroy(&*this) }
}
