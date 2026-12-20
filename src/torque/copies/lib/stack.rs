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

use crate::lib::deque::deque_string;
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stack_string {
    pub c: deque_string,
}

impl rt::Destroy for stack_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut stack_string) { stack_string::dtor(this) }
}

impl stack_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_string::__Cr_dtor_4743a(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_string::__Cr_new_e148f() } }

    #[inline]
    pub unsafe fn top(this: *mut Self) -> *mut string { deque_string::__Cr_back_1598a(&raw mut (*this).c) }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut string) {
        deque_string::__Cr_push_back_string_ref_e2408(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_string::pop_back(&raw mut (*this).c); }
}
