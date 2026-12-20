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
use crate::lib::queue::{queue_i32, queue_unique_ptr_Task};

impl rt::Destroy for queue_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_i32) { queue_i32::__Cr_dtor_c3927::<128, 128>(this) }
}

impl rt::Destroy for queue_unique_ptr_Task {
    #[inline(always)]
    unsafe fn destroy(this: *mut queue_unique_ptr_Task) { queue_unique_ptr_Task::__Cr_dtor_85011(this) }
}

impl queue_i32 {
    #[inline]
    pub unsafe fn push_i32_ref(this: *mut Self, __v: *const i32) {
        __Cr_deque_04573::<i32>::__Cr_push_back_T_8d4f9::<128>(&raw mut (*this).c, __v);
    }
}
