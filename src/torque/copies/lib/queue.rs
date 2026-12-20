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

use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::deque::deque_Block_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queue_Block_ptr {
    pub c: deque_Block_ptr,
}

impl rt::Destroy for queue_Block_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_Block_ptr) { queue_Block_ptr::dtor(this) }
}

impl queue_Block_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_Block_ptr::dtor(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: deque_Block_ptr::new() } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { deque_Block_ptr::empty(&raw const (*this).c) }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut Block { deque_Block_ptr::front(&raw mut (*this).c) }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *const *mut Block) { deque_Block_ptr::push_back(&raw mut (*this).c, __v); }

    #[inline]
    pub unsafe fn pop(this: *mut Self) { deque_Block_ptr::pop_front(&raw mut (*this).c); }
}
