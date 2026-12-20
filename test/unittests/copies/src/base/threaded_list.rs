// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/threaded-list.h

use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};

impl ThreadedListBase<ThreadedListTestNode, OtherTraits> {
    #[inline]
    pub unsafe fn add_front(this: *mut Self, v: *mut ThreadedListTestNode) {
        // DCHECK_NULL(*TLTraits::next(v));
        // DCHECK_NOT_NULL(v);
        let next = OtherTraits::next(v);
        *next = (*this).head;
        if (*this).head.is_null() {
            (*this).tail = next;
        }
        (*this).head = v;
    }

    #[inline]
    pub unsafe fn contains(this: *mut Self, v: *mut ThreadedListTestNode) -> bool {
        let mut it = Self::begin_mut(this);
        while !{
            let a = Self::end_mut(this);
            it.eq(a)
        } {
            if *ThreadedListBaseIterator::deref(&raw mut it) == v {
                return true;
            }
            ThreadedListBaseIterator::inc(&raw mut it);
        }
        false
    }

    #[inline]
    pub unsafe fn prepend(this: *mut Self, list: *mut Self) {
        if (*list).head.is_null() {
            return;
        }
        Self::ensure_valid_tail(this);
        let new_head = (*list).head;
        *(*list).tail = (*this).head;
        if (*this).head.is_null() {
            (*this).tail = (*list).tail;
        }
        (*this).head = new_head;
        Self::clear(list);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).head = (*other).head;
        (*this).tail = if !(*other).head.is_null() { (*other).tail } else { &raw mut (*this).head };
    }
}
