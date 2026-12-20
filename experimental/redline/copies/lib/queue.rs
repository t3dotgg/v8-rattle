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

use crate::experimental::redline::copies::lib::__algorithm::pop_heap::pop_heap___wrap_iter_Entry_ptr_less_Entry;
use crate::experimental::redline::copies::lib::__algorithm::push_heap::push_heap___wrap_iter_Entry_ptr_less_Entry;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::lib::__vector::vector::__Cr_vector_Entry_ac739;
use crate::lib::queue::priority_queue_Entry_vector_Entry_less_Entry;

impl priority_queue_Entry_vector_Entry_less_Entry {
    #[inline]
    pub unsafe fn push(this: *mut Self, __v: RarityState_Entry) {
        __Cr_vector_Entry_ac739::__Cr_push_back_T_780bf(&raw mut (*this).c, __v);
        push_heap___wrap_iter_Entry_ptr_less_Entry(
            __Cr_vector_Entry_ac739::begin(&raw mut (*this).c),
            __Cr_vector_Entry_ac739::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn __Cr_pop_1a988(this: *mut Self) {
        pop_heap___wrap_iter_Entry_ptr_less_Entry(
            __Cr_vector_Entry_ac739::begin(&raw mut (*this).c),
            __Cr_vector_Entry_ac739::end(&raw mut (*this).c),
            (*this).comp,
        );
        __Cr_vector_Entry_ac739::__Cr_pop_back_a6347(&raw mut (*this).c);
    }
}
