// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/queue

use crate::lib::deque::deque;
use crate::lib::queue::queue;
use crate::src::torque::cfg::Block;

impl queue<*mut Block, deque<*mut Block>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { deque::<*mut Block>::destroy_3::<64>(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn push_copy(this: *mut Self, __v: *const *mut Block) {
        deque::<*mut Block>::push_back_copy_block(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque::<*mut Block>::pop_front_block(&raw mut (*this).c); }
}

impl rt::Destroy for queue<*mut Block, deque<*mut Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue<*mut Block, deque<*mut Block>>) {
        queue::<*mut Block, deque<*mut Block>>::destroy(this)
    }
}
