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
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use rt::{Place as _, Ptr, Text as _};

impl stack<AsyncContext, deque<AsyncContext>> {
    #[inline]
    pub unsafe fn top(&self) -> Ptr<AsyncContext> { self.c.back() }
}
