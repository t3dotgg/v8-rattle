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

impl stack<string, deque<string>> {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { deque::<string>::destroy_3::<21>(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn top_mut_string(this: *mut Self) -> *mut string {
        deque::<string>::back_mut_string(&raw mut (*this).c)
    }

    #[inline]
    pub unsafe fn push_string(this: *mut Self, __v: *mut string) {
        deque::<string>::push_back_string(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop_string(this: *mut Self) { deque::<string>::pop_back_string(&raw mut (*this).c); }
}

impl rt::Destroy for stack<string, deque<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack<string, deque<string>>) { stack::<string, deque<string>>::destroy_string(this) }
}
