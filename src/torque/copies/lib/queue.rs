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
use rt::{Place as _, Ptr, Text as _};

impl queue<Ptr<Block>, deque<Ptr<Block>>> {
    #[inline]
    pub unsafe fn destroy_block(&self) { self.c.destroy_3::<64>(); }

    #[inline]
    pub unsafe fn push_copy(&self, __v: Ptr<Ptr<Block>>) { self.c.push_back_copy_block(__v); }

    #[inline]
    pub unsafe fn pop_block(&self) { self.c.pop_front_block(); }
}

impl rt::Destroy for queue<Ptr<Block>, deque<Ptr<Block>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue<Ptr<Block>, deque<Ptr<Block>>>) {
        queue::<Ptr<Block>, deque<Ptr<Block>>>::destroy_block(&*this)
    }
}
