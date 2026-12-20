// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use crate::test_::unittests::heap::list_unittest::TestChunk;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List_TestChunk {
    pub front_: *mut TestChunk,
    pub back_: *mut TestChunk,
    pub size_: usize,
}

impl List_TestChunk {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { front_: std::ptr::null_mut::<TestChunk>(), back_: std::ptr::null_mut::<TestChunk>(), size_: 0 }
    }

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
            (*this).back_ = ListNode_TestChunk::prev(TestChunk::list_node(element));
        }
        if (*this).front_ == element {
            (*this).front_ = ListNode_TestChunk::next(TestChunk::list_node(element));
        }
        let next = ListNode_TestChunk::next(TestChunk::list_node(element));
        let prev = ListNode_TestChunk::prev(TestChunk::list_node(element));
        if !next.is_null() {
            ListNode_TestChunk::set_prev(TestChunk::list_node(next), prev);
        }
        if !prev.is_null() {
            ListNode_TestChunk::set_next(TestChunk::list_node(prev), next);
        }
        ListNode_TestChunk::set_prev(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
        ListNode_TestChunk::set_next(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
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
    pub unsafe fn Empty(this: *const Self) -> bool { (*this).size_ == 0 }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut TestChunk { (*this).front_ }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TestChunk { (*this).back_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn AddFirstElement(this: *mut Self, element: *mut TestChunk) {
        ListNode_TestChunk::set_prev(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
        ListNode_TestChunk::set_next(TestChunk::list_node(element), std::ptr::null_mut::<TestChunk>());
        (*this).front_ = element;
        (*this).back_ = element;
    }

    #[inline]
    pub unsafe fn InsertAfter(this: *mut Self, element: *mut TestChunk, other: *mut TestChunk) {
        let other_next = ListNode_TestChunk::next(TestChunk::list_node(other));
        ListNode_TestChunk::set_next(TestChunk::list_node(element), other_next);
        ListNode_TestChunk::set_prev(TestChunk::list_node(element), other);
        ListNode_TestChunk::set_next(TestChunk::list_node(other), element);
        if !other_next.is_null() {
            ListNode_TestChunk::set_prev(TestChunk::list_node(other_next), element);
        } else {
            (*this).back_ = element;
        }
    }

    #[inline]
    pub unsafe fn InsertBefore(this: *mut Self, element: *mut TestChunk, other: *mut TestChunk) {
        let other_prev = ListNode_TestChunk::prev(TestChunk::list_node(other));
        ListNode_TestChunk::set_next(TestChunk::list_node(element), other);
        ListNode_TestChunk::set_prev(TestChunk::list_node(element), other_prev);
        ListNode_TestChunk::set_prev(TestChunk::list_node(other), element);
        if !other_prev.is_null() {
            ListNode_TestChunk::set_next(TestChunk::list_node(other_prev), element);
        } else {
            (*this).front_ = element;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListNode_TestChunk {
    pub next_: *mut TestChunk,
    pub prev_: *mut TestChunk,
}

impl ListNode_TestChunk {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { next_: std::ptr::null_mut::<TestChunk>(), prev_: std::ptr::null_mut::<TestChunk>() };
        Self::Initialize(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut TestChunk { (*this).next_ }

    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut TestChunk { (*this).prev_ }

    #[inline]
    pub unsafe fn next_const(self) -> *const TestChunk { self.next_ }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self) {
        (*this).next_ = std::ptr::null_mut::<TestChunk>();
        (*this).prev_ = std::ptr::null_mut::<TestChunk>();
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut TestChunk) { (*this).next_ = next; }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, prev: *mut TestChunk) { (*this).prev_ = prev; }
}
