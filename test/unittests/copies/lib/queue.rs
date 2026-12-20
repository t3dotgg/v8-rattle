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

use crate::src::copies::lib::deque::deque_i32;
use crate::src::copies::lib::queue::queue_unique_ptr_Task;
use crate::test_::unittests::copies::lib::deque::swap_unique_ptr_Task_d3fe;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_i32 {
    pub c: deque_i32,
}

impl rt::Destroy for queue_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_i32) { queue_i32::dtor(this) }
}

impl queue_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_i32::dtor(&raw mut (*this).c); }
}

impl rt::Destroy for queue_unique_ptr_Task {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_unique_ptr_Task) { queue_unique_ptr_Task::dtor(this) }
}

impl queue_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_i32::new() } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_i32::empty(&raw const (*this).c) }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i32 { deque_i32::front(&raw mut (*this).c) }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const i32) {
        deque_i32::__Cr_push_back_i32_ref_8f96b(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_i32::pop_front(&raw mut (*this).c); }
}

impl queue_unique_ptr_Task {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __q: *mut Self) {
        swap_unique_ptr_Task_d3fe(&raw mut (*this).c, &raw mut (*__q).c);
    }
}
