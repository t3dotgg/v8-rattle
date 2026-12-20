// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/doubly-threaded-list.h

use crate::src::base::doubly_threaded_list::{
    DoublyThreadedListTraits, DoublyThreadedList_Elem_ptr_end_iterator, base_DoublyThreadedList_Elem_ptr_54511,
    base_DoublyThreadedList_Elem_ptr_723e6, base_DoublyThreadedList_Elem_ptr_iterator_98ae7,
};
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTest_BasicTest_Test_TestBody_Elem, DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
};

impl DoublyThreadedListTraits<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem> {
    #[inline]
    pub unsafe fn base_prev_Elem_ptr_da0b8(
        t: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    ) -> *mut *mut *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
        DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem::prev(t)
    }

    #[inline]
    pub unsafe fn base_next_Elem_ptr_c42ae(
        t: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    ) -> *mut *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem {
        DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem::next(t)
    }
}

impl DoublyThreadedListTraits<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem> {
    #[inline]
    pub unsafe fn base_prev_Elem_ptr_63dd8(
        t: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    ) -> *mut *mut *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
        DoublyThreadedListTest_BasicTest_Test_TestBody_Elem::prev(t)
    }

    #[inline]
    pub unsafe fn base_next_Elem_ptr_cb0a8(
        t: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    ) -> *mut *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem {
        DoublyThreadedListTest_BasicTest_Test_TestBody_Elem::next(t)
    }
}

impl base_DoublyThreadedList_Elem_ptr_iterator_98ae7 {
    #[inline]
    pub unsafe fn base_op_inc_d02ca(this: *mut Self) -> *mut Self {
        (*this).curr_ = *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_next_Elem_ptr_c42ae((*this).curr_);
        this
    }

    #[inline]
    pub unsafe fn base_op_eq_end_iterator_763a1(this: *mut Self, p1: DoublyThreadedList_Elem_ptr_end_iterator) -> bool {
        !DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::non_empty(
            (*this).curr_,
        )
    }
}

impl base_DoublyThreadedList_Elem_ptr_723e6 {
    /// Removes `x` from the list. Iterators that are currently on `x` are
    /// invalidated. To remove while iterating, use RemoveAt.
    #[inline]
    pub unsafe fn base_Remove_Elem_ptr_6ec9b(x: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem) {
        if (*DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_prev_Elem_ptr_da0b8(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_prev_Elem_ptr_da0b8(x);
        let next = DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_next_Elem_ptr_c42ae(x);
        **prev = *next;
        if DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::non_empty(*next) {
            *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_prev_Elem_ptr_da0b8(*next) = *prev;
        }
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_prev_Elem_ptr_da0b8(x) = std::ptr::null_mut::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>();
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_next_Elem_ptr_c42ae(x) = std::ptr::null_mut::<DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>();
    }

    /// Add `x` at the beginning of the list. `x` will not be visible to any
    /// existing iterator. Does not invalidate any existing iterator.
    #[inline]
    pub unsafe fn base_PushFront_Elem_ptr_3015f(
        this: *mut Self,
        x: *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    ) {
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_next_Elem_ptr_c42ae(x) = (*this).head_;
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_prev_Elem_ptr_da0b8(x) = &raw mut (*this).head_;
        if DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::non_empty(
            (*this).head_,
        ) {
            *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_prev_Elem_ptr_da0b8((*this).head_) = DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_next_Elem_ptr_c42ae(x);
        }
        (*this).head_ = x;
    }

    /// Removes the element at `it`, and make `it` point to the next element.
    /// Iterators on the same element as `it` are invalidated. Other iterators are
    /// not affected.
    #[inline]
    pub unsafe fn base_RemoveAt_iterator_ref_aebfa(
        this: *mut Self,
        it: *mut base_DoublyThreadedList_Elem_ptr_iterator_98ae7,
    ) -> base_DoublyThreadedList_Elem_ptr_iterator_98ae7 {
        let curr = base_DoublyThreadedList_Elem_ptr_iterator_98ae7::op_deref(it);
        let next = *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>::base_next_Elem_ptr_c42ae(curr);
        Self::base_Remove_Elem_ptr_6ec9b(curr);
        base_DoublyThreadedList_Elem_ptr_iterator_98ae7::new(next)
    }
}

impl base_DoublyThreadedList_Elem_ptr_54511 {
    #[inline]
    pub unsafe fn base_Remove_Elem_ptr_1ed61(x: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem) {
        if (*DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_prev_Elem_ptr_63dd8(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_prev_Elem_ptr_63dd8(x);
        let next = DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_next_Elem_ptr_cb0a8(x);
        **prev = *next;
        if DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::non_empty(*next) {
            *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_prev_Elem_ptr_63dd8(*next) = *prev;
        }
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_prev_Elem_ptr_63dd8(x) = std::ptr::null_mut::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>();
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_next_Elem_ptr_cb0a8(x) = std::ptr::null_mut::<DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>();
    }

    #[inline]
    pub unsafe fn base_PushFront_Elem_ptr_7dc5c(
        this: *mut Self,
        x: *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    ) {
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_next_Elem_ptr_cb0a8(x) = (*this).head_;
        *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_prev_Elem_ptr_63dd8(x) = &raw mut (*this).head_;
        if DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::non_empty(
            (*this).head_,
        ) {
            *DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_prev_Elem_ptr_63dd8((*this).head_) = DoublyThreadedListTraits::<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>::base_next_Elem_ptr_cb0a8(x);
        }
        (*this).head_ = x;
    }
}
