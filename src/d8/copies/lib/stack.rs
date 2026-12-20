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

use crate::lib::deque::__Cr_deque_04573;
use crate::lib::stack::stack_AsyncContext;
use crate::src::d8::async_hooks_wrapper::AsyncContext;

impl stack_AsyncContext {
    #[inline]
    pub unsafe fn top_const(this: *const Self) -> *const AsyncContext {
        __Cr_deque_04573::<AsyncContext>::back_const(&raw const (*this).c)
    }
}
