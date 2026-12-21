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
use crate::lib::queue::{QueueTask, queue};
use rt::{Place as _, Ptr, Text as _};

impl queue<i32, deque<i32>> {
    #[inline]
    pub unsafe fn push_copy(&self, __v: Ptr<i32>) { self.c.push_back_copy::<128>(__v); }
}

impl rt::Destroy for queue<i32, deque<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue<i32, deque<i32>>) { queue::<i32, deque<i32>>::destroy_2::<128, 128>(&*this) }
}

impl rt::Destroy for QueueTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueueTask) { QueueTask::destroy::<64, 64>(&*this) }
}
