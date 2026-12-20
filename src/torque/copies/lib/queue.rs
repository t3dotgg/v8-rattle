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

use crate::lib::deque::__Cr_deque_04573;
use crate::lib::queue::queue_Block_ptr;
use crate::src::torque::cfg::Block;

impl rt::Destroy for queue_Block_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_Block_ptr) { queue_Block_ptr::__Cr_dtor_177b2(this) }
}

impl queue_Block_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_177b2(this: *mut Self) {
        __Cr_deque_04573::<*mut Block>::__Cr_dtor_09bf2(&raw mut (*this).c);
    }

    #[inline]
    pub unsafe fn push_Block_ptr_ref(this: *mut Self, __v: *const *mut Block) {
        __Cr_deque_04573::<*mut Block>::push_back_Block_ptr_ref(&raw mut (*this).c, __v);
    }

    #[inline]
    pub unsafe fn __Cr_pop_6e97c(this: *mut Self) {
        __Cr_deque_04573::<*mut Block>::__Cr_pop_front_7b8a0(&raw mut (*this).c);
    }
}
