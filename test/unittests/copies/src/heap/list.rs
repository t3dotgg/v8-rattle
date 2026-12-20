// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use crate::src::heap::list::{List, ListNode};
use crate::test_::unittests::heap::list_unittest::TestChunk;

impl List<TestChunk> {
    #[inline]
    pub unsafe fn PushBack(this: *mut Self, element: *mut TestChunk) {
        if !(*this).back_.is_null() {
            Self::InsertAfter(this, element, (*this).back_);
        } else {
            Self::AddFirstElement(this, element);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn PushFront(this: *mut Self, element: *mut TestChunk) {
        if !(*this).front_.is_null() {
            Self::InsertBefore(this, element, (*this).front_);
        } else {
            Self::AddFirstElement(this, element);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, element: *mut TestChunk) {
        if (*this).back_ == element {
            (*this).back_ = ListNode::<TestChunk>::prev(TestChunk::list_node(element));
        }
        if (*this).front_ == element {
            (*this).front_ = ListNode::<TestChunk>::next(TestChunk::list_node(element));
        }
        let next = ListNode::<TestChunk>::next(TestChunk::list_node(element));
        let prev = ListNode::<TestChunk>::prev(TestChunk::list_node(element));
        if !next.is_null() {
            ListNode::<TestChunk>::set_prev(TestChunk::list_node(next), prev);
        }
        if !prev.is_null() {
            ListNode::<TestChunk>::set_next(TestChunk::list_node(prev), next);
        }
        ListNode::<TestChunk>::set_prev(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
        ListNode::<TestChunk>::set_next(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
        (*this).size_ = (*this).size_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, element: *const TestChunk) -> bool {
        let mut it = (*this).front_ as *const TestChunk;
        while !it.is_null() {
            if it == element {
                return true;
            }
            it = (*TestChunk::list_node_const(it)).next_const();
        }
        false
    }

    #[inline]
    pub unsafe fn AddFirstElement(this: *mut Self, element: *mut TestChunk) {
        ListNode::<TestChunk>::set_prev(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
        ListNode::<TestChunk>::set_next(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
        (*this).front_ = element;
        (*this).back_ = element;
    }

    #[inline]
    pub unsafe fn InsertAfter(this: *mut Self, element: *mut TestChunk, other: *mut TestChunk) {
        let other_next = ListNode::<TestChunk>::next(TestChunk::list_node(other));
        ListNode::<TestChunk>::set_next(TestChunk::list_node(element), other_next);
        ListNode::<TestChunk>::set_prev(TestChunk::list_node(element), other);
        ListNode::<TestChunk>::set_next(TestChunk::list_node(other), element);
        if !other_next.is_null() {
            ListNode::<TestChunk>::set_prev(TestChunk::list_node(other_next), element);
        } else {
            (*this).back_ = element;
        }
    }

    #[inline]
    pub unsafe fn InsertBefore(this: *mut Self, element: *mut TestChunk, other: *mut TestChunk) {
        let other_prev = ListNode::<TestChunk>::prev(TestChunk::list_node(other));
        ListNode::<TestChunk>::set_next(TestChunk::list_node(element), other);
        ListNode::<TestChunk>::set_prev(TestChunk::list_node(element), other_prev);
        ListNode::<TestChunk>::set_prev(TestChunk::list_node(other), element);
        if !other_prev.is_null() {
            ListNode::<TestChunk>::set_next(TestChunk::list_node(other_prev), element);
        } else {
            (*this).front_ = element;
        }
    }
}
