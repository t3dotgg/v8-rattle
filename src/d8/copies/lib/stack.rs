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

use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::deque::deque_AsyncContext;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_AsyncContext {
    pub c: deque_AsyncContext,
}

impl stack_AsyncContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_AsyncContext::dtor(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_AsyncContext::new() } }

    #[inline]
    pub unsafe fn top(this: *const Self) -> *const AsyncContext { deque_AsyncContext::back(&raw const (*this).c) }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const AsyncContext) {
        deque_AsyncContext::push_back(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_AsyncContext::pop_back(&raw mut (*this).c); }
}
