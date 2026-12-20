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
use crate::experimental::redline::copies::lib::__functional::operations::less_Entry;
use crate::experimental::redline::copies::lib::__vector::vector::vector_Entry;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct priority_queue_Entry_vector_Entry_less_Entry {
    pub c: vector_Entry,
    pub comp: less_Entry,
}

impl priority_queue_Entry_vector_Entry_less_Entry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Entry::dtor(&raw mut (*this).c); }

    #[inline]
    pub unsafe fn new() -> Self { Self { c: vector_Entry::new(), comp: rt::zeroed!(less_Entry) } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { vector_Entry::empty(&raw const (*this).c) }

    #[inline]
    pub unsafe fn top(this: *const Self) -> *const RarityState_Entry { vector_Entry::front(&raw const (*this).c) }

    #[inline]
    pub unsafe fn push(this: *mut Self, __v: *mut RarityState_Entry) {
        vector_Entry::push_back(&raw mut (*this).c, __v);
        push_heap___wrap_iter_Entry_ptr_less_Entry(
            vector_Entry::begin(&raw mut (*this).c),
            vector_Entry::end(&raw mut (*this).c),
            (*this).comp,
        );
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        pop_heap___wrap_iter_Entry_ptr_less_Entry(
            vector_Entry::begin(&raw mut (*this).c),
            vector_Entry::end(&raw mut (*this).c),
            (*this).comp,
        );
        vector_Entry::pop_back(&raw mut (*this).c);
    }
}
