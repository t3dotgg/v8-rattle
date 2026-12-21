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

use crate::lib::deque::deque;
use crate::lib::stack::stack;
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

impl stack<string, deque<string>> {
    #[inline]
    pub unsafe fn destroy_string(&self) { self.c.destroy_3::<21>(); }

    #[inline]
    pub unsafe fn top_mut_string(&self) -> Ptr<string> { self.c.back_mut_string() }

    #[inline]
    pub unsafe fn push(&self, __v: Ptr<string>) { self.c.push_back_string(__v); }

    #[inline]
    pub unsafe fn pop_string(&self) { self.c.pop_back_string(); }
}

impl rt::Destroy for stack<string, deque<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<string, deque<string>>) {
        stack::<string, deque<string>>::destroy_string(&*this)
    }
}
