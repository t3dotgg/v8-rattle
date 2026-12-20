// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use crate::lib::__utility::exchange::__Cr_exchange_T_mutrtcvoid_ref_42_f4029;
use crate::src::copies::lib::__utility::exchange::exchange_usize_i32;
use crate::src::heap::mutable_page::MutablePage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List<T> {
    pub front_: *mut T,
    pub back_: *mut T,
    pub size_: usize,
}

impl<T: Copy> List<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { front_: std::ptr::null_mut::<T>(), back_: std::ptr::null_mut::<T>(), size_: 0 }
    }

    #[inline]
    pub unsafe fn Empty(this: *const Self) -> bool { (*this).size_ == 0 }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { (*this).front_ }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut T { (*this).back_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }
}

impl List<MutablePage> {
    #[inline]
    pub unsafe fn new_List_MutablePage_ref(other: *mut Self) -> Self {
        Self {
            front_: __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<MutablePage>(
                &raw mut (*other).front_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            back_: __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<MutablePage>(
                &raw mut (*other).back_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            size_: exchange_usize_i32(&raw mut (*other).size_, 0),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).front_ = __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<MutablePage>(
            &raw mut (*other).front_,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).back_ = __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<MutablePage>(
            &raw mut (*other).back_,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).size_ = exchange_usize_i32(&raw mut (*other).size_, 0);
        this
    }

    #[inline]
    pub unsafe fn PushBack_MutablePage_ptr(this: *mut Self, element: *mut MutablePage) {
        if !(*this).back_.is_null() {
            Self::InsertAfter_MutablePage_ptr(this, element, (*this).back_);
        } else {
            Self::AddFirstElement_MutablePage_ptr(this, element);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn PushFront_MutablePage_ptr(this: *mut Self, element: *mut MutablePage) {
        if !(*this).front_.is_null() {
            Self::InsertBefore_MutablePage_ptr(this, element, (*this).front_);
        } else {
            Self::AddFirstElement_MutablePage_ptr(this, element);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Remove_MutablePage_ptr(this: *mut Self, element: *mut MutablePage) {
        if (*this).back_ == element {
            (*this).back_ = ListNode::<MutablePage>::prev(MutablePage::list_node(element));
        }
        if (*this).front_ == element {
            (*this).front_ = ListNode::<MutablePage>::next(MutablePage::list_node(element));
        }
        let next = ListNode::<MutablePage>::next(MutablePage::list_node(element));
        let prev = ListNode::<MutablePage>::prev(MutablePage::list_node(element));
        if !next.is_null() {
            ListNode::<MutablePage>::set_prev(MutablePage::list_node(next), prev);
        }
        if !prev.is_null() {
            ListNode::<MutablePage>::set_next(MutablePage::list_node(prev), next);
        }
        ListNode::<MutablePage>::set_prev(MutablePage::list_node(element), std::ptr::null_mut::<MutablePage>());
        ListNode::<MutablePage>::set_next(MutablePage::list_node(element), std::ptr::null_mut::<MutablePage>());
        (*this).size_ = (*this).size_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const MutablePage { (*this).front_ }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const MutablePage { (*this).back_ }

    #[inline]
    pub unsafe fn AddFirstElement_MutablePage_ptr(this: *mut Self, element: *mut MutablePage) {
        ListNode::<MutablePage>::set_prev(MutablePage::list_node(element), std::ptr::null_mut::<MutablePage>());
        ListNode::<MutablePage>::set_next(MutablePage::list_node(element), std::ptr::null_mut::<MutablePage>());
        (*this).front_ = element;
        (*this).back_ = element;
    }

    #[inline]
    pub unsafe fn InsertAfter_MutablePage_ptr(this: *mut Self, element: *mut MutablePage, other: *mut MutablePage) {
        let other_next = ListNode::<MutablePage>::next(MutablePage::list_node(other));
        ListNode::<MutablePage>::set_next(MutablePage::list_node(element), other_next);
        ListNode::<MutablePage>::set_prev(MutablePage::list_node(element), other);
        ListNode::<MutablePage>::set_next(MutablePage::list_node(other), element);
        if !other_next.is_null() {
            ListNode::<MutablePage>::set_prev(MutablePage::list_node(other_next), element);
        } else {
            (*this).back_ = element;
        }
    }

    #[inline]
    pub unsafe fn InsertBefore_MutablePage_ptr(this: *mut Self, element: *mut MutablePage, other: *mut MutablePage) {
        let other_prev = ListNode::<MutablePage>::prev(MutablePage::list_node(other));
        ListNode::<MutablePage>::set_next(MutablePage::list_node(element), other);
        ListNode::<MutablePage>::set_prev(MutablePage::list_node(element), other_prev);
        ListNode::<MutablePage>::set_prev(MutablePage::list_node(other), element);
        if !other_prev.is_null() {
            ListNode::<MutablePage>::set_next(MutablePage::list_node(other_prev), element);
        } else {
            (*this).front_ = element;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListNode<T> {
    pub next_: *mut T,
    pub prev_: *mut T,
}

impl<T: Copy> ListNode<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { next_: std::ptr::null_mut::<T>(), prev_: std::ptr::null_mut::<T>() };
        Self::Initialize(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut T { (*this).next_ }

    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut T { (*this).prev_ }

    #[inline]
    pub unsafe fn next_const(self) -> *const T { self.next_ }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self) {
        (*this).next_ = std::ptr::null_mut::<T>();
        (*this).prev_ = std::ptr::null_mut::<T>();
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut T) { (*this).next_ = next; }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, prev: *mut T) { (*this).prev_ = prev; }
}
