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
use crate::lib::stack::StackString_2;
use crate::lib::string::basic_string;

impl StackString_2 {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) { deque::<basic_string<i8>>::destroy_3::<21>(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn top_string(this: *mut Self) -> *mut basic_string<i8> {
        deque::<basic_string<i8>>::back_string(&raw mut (*this).c)
    }

    #[inline]
    pub unsafe fn push_move_string(this: *mut Self, __v: *mut basic_string<i8>) {
        deque::<basic_string<i8>>::push_back_move_string(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop_string(this: *mut Self) { deque::<basic_string<i8>>::pop_back_string(&raw mut (*this).c); }
}

impl rt::Destroy for StackString_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackString_2) { StackString_2::destroy_string(this) }
}
