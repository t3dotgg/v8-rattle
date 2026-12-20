// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/doubly-threaded-list.h

use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTest_BasicTest_Test_TestBody_Elem, DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DoublyThreadedListTraits_Elem_ptr_dfa4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DoublyThreadedListTraits_Elem_ptr_5f978 {
    pub _empty: u8,
}

impl base_DoublyThreadedListTraits_Elem_ptr_dfa4f {
    #[inline]
    pub unsafe fn prev(
        t: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    ) -> *mut *mut *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
        DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem::prev(t)
    }
}

impl base_DoublyThreadedListTraits_Elem_ptr_5f978 {
    #[inline]
    pub unsafe fn prev(
        t: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    ) -> *mut *mut *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
        DoublyThreadedListTest_BasicTest_Test_TestBody_Elem::prev(t)
    }
}

impl base_DoublyThreadedListTraits_Elem_ptr_dfa4f {
    #[inline]
    pub unsafe fn next(
        t: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    ) -> *mut *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
        DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem::next(t)
    }
}

impl base_DoublyThreadedListTraits_Elem_ptr_5f978 {
    #[inline]
    pub unsafe fn next(
        t: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    ) -> *mut *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
        DoublyThreadedListTest_BasicTest_Test_TestBody_Elem::next(t)
    }
}

impl base_DoublyThreadedListTraits_Elem_ptr_dfa4f {
    #[inline]
    pub unsafe fn non_empty(t: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem) -> bool { !t.is_null() }
}

impl base_DoublyThreadedListTraits_Elem_ptr_5f978 {
    #[inline]
    pub unsafe fn non_empty(t: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem) -> bool { !t.is_null() }
}

// `DoublyThreadedList` is an intrusive doubly-linked list that threads through
// its nodes, somewhat like `v8::base::ThreadedList`.
//
// Of interest is the fact that instead of having regular next/prev pointers,
// nodes have a regular "next" pointer, but their "prev" pointer contains the
// address of the "next" of the previous element. This way, removing an element
// doesn't require special treatment for the head of the list, and does not
// even require to know the head of the list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DoublyThreadedList_Elem_ptr_723e6 {
    pub head_: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DoublyThreadedList_Elem_ptr_54511 {
    pub head_: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
}

// Since C++17, it is possible to have a sentinel end-iterator that is not an
// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_Elem_ptr_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DoublyThreadedList_Elem_ptr_iterator_98ae7 {
    pub curr_: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_DoublyThreadedList_Elem_ptr_iterator_770f1 {
    pub curr_: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
}

impl base_DoublyThreadedList_Elem_ptr_iterator_98ae7 {
    #[inline]
    pub unsafe fn new(head: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem) -> Self {
        Self { curr_: head }
    }
}

impl base_DoublyThreadedList_Elem_ptr_iterator_770f1 {
    #[inline]
    pub unsafe fn new(head: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem) -> Self { Self { curr_: head } }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
        (*this).curr_
    }
}

impl base_DoublyThreadedList_Elem_ptr_iterator_98ae7 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
        (*this).curr_
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).curr_ = *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::next((*this).curr_);
        this
    }

    #[inline]
    pub unsafe fn op_eq(this: *mut Self, p1: DoublyThreadedList_Elem_ptr_end_iterator) -> bool {
        !base_DoublyThreadedListTraits_Elem_ptr_dfa4f::non_empty((*this).curr_)
    }
}

impl base_DoublyThreadedList_Elem_ptr_723e6 {
    // Removes `x` from the list. Iterators that are currently on `x` are
    // invalidated. To remove while iterating, use RemoveAt.
    #[inline]
    pub unsafe fn Remove(x: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem) {
        if (*base_DoublyThreadedListTraits_Elem_ptr_dfa4f::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = base_DoublyThreadedListTraits_Elem_ptr_dfa4f::prev(x);
        let next = base_DoublyThreadedListTraits_Elem_ptr_dfa4f::next(x);
        **prev = *next;
        if base_DoublyThreadedListTraits_Elem_ptr_dfa4f::non_empty(*next) {
            *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::prev(*next) = *prev;
        }
        *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::prev(x) =
            std::ptr::null_mut::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>();
        *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::next(x) =
            std::ptr::null_mut::<DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>();
    }
}

impl base_DoublyThreadedList_Elem_ptr_54511 {
    #[inline]
    pub unsafe fn Remove(x: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem) {
        if (*base_DoublyThreadedListTraits_Elem_ptr_5f978::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = base_DoublyThreadedListTraits_Elem_ptr_5f978::prev(x);
        let next = base_DoublyThreadedListTraits_Elem_ptr_5f978::next(x);
        **prev = *next;
        if base_DoublyThreadedListTraits_Elem_ptr_5f978::non_empty(*next) {
            *base_DoublyThreadedListTraits_Elem_ptr_5f978::prev(*next) = *prev;
        }
        *base_DoublyThreadedListTraits_Elem_ptr_5f978::prev(x) =
            std::ptr::null_mut::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>();
        *base_DoublyThreadedListTraits_Elem_ptr_5f978::next(x) =
            std::ptr::null_mut::<DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>();
    }
}

impl base_DoublyThreadedList_Elem_ptr_723e6 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { head_: std::ptr::null_mut::<DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>() }
    }
}

impl base_DoublyThreadedList_Elem_ptr_54511 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { head_: std::ptr::null_mut::<DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>() }
    }
}

impl base_DoublyThreadedList_Elem_ptr_723e6 {
    // Add `x` at the beginning of the list. `x` will not be visible to any
    // existing iterator. Does not invalidate any existing iterator.
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem) {
        *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::next(x) = (*this).head_;
        *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::prev(x) = &raw mut (*this).head_;
        if base_DoublyThreadedListTraits_Elem_ptr_dfa4f::non_empty((*this).head_) {
            *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::prev((*this).head_) =
                base_DoublyThreadedListTraits_Elem_ptr_dfa4f::next(x);
        }
        (*this).head_ = x;
    }
}

impl base_DoublyThreadedList_Elem_ptr_54511 {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem) {
        *base_DoublyThreadedListTraits_Elem_ptr_5f978::next(x) = (*this).head_;
        *base_DoublyThreadedListTraits_Elem_ptr_5f978::prev(x) = &raw mut (*this).head_;
        if base_DoublyThreadedListTraits_Elem_ptr_5f978::non_empty((*this).head_) {
            *base_DoublyThreadedListTraits_Elem_ptr_5f978::prev((*this).head_) =
                base_DoublyThreadedListTraits_Elem_ptr_5f978::next(x);
        }
        (*this).head_ = x;
    }
}

impl base_DoublyThreadedList_Elem_ptr_723e6 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        !base_DoublyThreadedListTraits_Elem_ptr_dfa4f::non_empty((*this).head_)
    }
}

impl base_DoublyThreadedList_Elem_ptr_54511 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        !base_DoublyThreadedListTraits_Elem_ptr_5f978::non_empty((*this).head_)
    }
}

impl base_DoublyThreadedList_Elem_ptr_723e6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> base_DoublyThreadedList_Elem_ptr_iterator_98ae7 {
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::new((*this).head_)
    }
}

impl base_DoublyThreadedList_Elem_ptr_54511 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> base_DoublyThreadedList_Elem_ptr_iterator_770f1 {
        base_DoublyThreadedList_Elem_ptr_iterator_770f1::new((*this).head_)
    }
}

impl base_DoublyThreadedList_Elem_ptr_723e6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_Elem_ptr_end_iterator {
        DoublyThreadedList_Elem_ptr_end_iterator { _empty: 0 }
    }

    // Removes the element at `it`, and make `it` point to the next element.
    // Iterators on the same element as `it` are invalidated. Other iterators are
    // not affected.
    #[inline]
    pub unsafe fn RemoveAt(
        this: *mut Self,
        it: *mut base_DoublyThreadedList_Elem_ptr_iterator_98ae7,
    ) -> base_DoublyThreadedList_Elem_ptr_iterator_98ae7 {
        let curr = base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(it);
        let next = *base_DoublyThreadedListTraits_Elem_ptr_dfa4f::next(curr);
        Self::Remove(curr);
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::new(next)
    }
}
