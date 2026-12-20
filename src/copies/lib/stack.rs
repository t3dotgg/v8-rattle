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
use crate::lib::stack::{StackFormatterState, StackI32Deque, StackIsize, StackState, StackString};
use crate::third_party::inspector_protocol::crdtp::json::{Container, State};

impl StackState {
    #[inline]
    pub unsafe fn emplace(this: *mut Self, __args: *mut Container) -> *mut State {
        deque::<State>::emplace_back_container(&raw mut (*this).c, __args)
    }
}

impl rt::Destroy for StackFormatterState {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackFormatterState) { StackFormatterState::destroy::<32, 32>(this) }
}

impl rt::Destroy for StackI32Deque {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackI32Deque) { StackI32Deque::destroy::<128, 128>(this) }
}

impl rt::Destroy for StackIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackIsize) { StackIsize::destroy::<64, 64>(this) }
}

impl rt::Destroy for StackString {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackString) { StackString::destroy::<32, 32>(this) }
}
