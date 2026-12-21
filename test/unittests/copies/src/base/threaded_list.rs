// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/threaded-list.h

use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListTraits};
use crate::test_::unittests::base::threaded_list_unittest::{OtherTraits, ThreadedListTestNode};
use rt::{Place as _, Ptr, Text as _};

impl ThreadedListTraits<ThreadedListTestNode> {
    #[inline]
    pub unsafe fn next(t: Ptr<ThreadedListTestNode>) -> Ptr<Ptr<ThreadedListTestNode>> { t.next() }
}

impl ThreadedListBase<ThreadedListTestNode, OtherTraits> {
    #[inline]
    pub unsafe fn add_front(&self, v: Ptr<ThreadedListTestNode>) {
        // DCHECK_NULL(*TLTraits::next(v));
        // DCHECK_NOT_NULL(v);
        let next = OtherTraits::next(v);
        *next.m() = self.head;
        if self.head.is_null() {
            self.m().tail = next;
        }
        self.m().head = v;
    }

    #[inline]
    pub unsafe fn contains(&self, v: Ptr<ThreadedListTestNode>) -> bool {
        let it = self.begin_mut();
        while !{
            let a = self.end_mut();
            it.eq(a)
        } {
            if *it.deref() == v {
                return true;
            }
            it.inc();
        }
        false
    }

    #[inline]
    pub unsafe fn prepend(&self, list: Ptr<Self>) {
        if list.head.is_null() {
            return;
        }
        self.ensure_valid_tail();
        let new_head = list.head;
        *list.tail.m() = self.head;
        if self.head.is_null() {
            self.m().tail = list.tail;
        }
        self.m().head = new_head;
        list.clear();
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().head = other.head;
        self.m().tail = if !other.head.is_null() { other.tail } else { self.head.p() };
        self.p()
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().head = other.head;
        self.m().tail = if !other.head.is_null() { other.tail } else { self.head.p() };
    }
}
