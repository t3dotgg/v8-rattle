// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use crate::lib::utility::exchange;
use crate::src::heap::mutable_page;
use crate::src::heap::mutable_page::MutablePage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List<T> {
    pub front: *mut T,
    pub back: *mut T,
    pub size: usize,
}

impl<T: Copy> List<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { front: std::ptr::null_mut::<T>(), back: std::ptr::null_mut::<T>(), size: 0 } }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, element: *mut T)
    where
        T: mutable_page::ListNode,
    {
        if !(*this).back.is_null() {
            Self::insert_after(this, element, (*this).back);
        } else {
            Self::add_first_element(this, element);
        }
        (*this).size = (*this).size.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, element: *mut T)
    where
        T: mutable_page::ListNode,
    {
        if !(*this).front.is_null() {
            Self::insert_before(this, element, (*this).front);
        } else {
            Self::add_first_element(this, element);
        }
        (*this).size = (*this).size.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, element: *mut T)
    where
        T: mutable_page::ListNode,
    {
        if (*this).back == element {
            (*this).back = ListNode::<T>::prev(<T as mutable_page::ListNode>::list_node(element));
        }
        if (*this).front == element {
            (*this).front = ListNode::<T>::next(<T as mutable_page::ListNode>::list_node(element));
        }
        let next = ListNode::<T>::next(<T as mutable_page::ListNode>::list_node(element));
        let prev = ListNode::<T>::prev(<T as mutable_page::ListNode>::list_node(element));
        if !next.is_null() {
            ListNode::<T>::set_prev(<T as mutable_page::ListNode>::list_node(next), prev);
        }
        if !prev.is_null() {
            ListNode::<T>::set_next(<T as mutable_page::ListNode>::list_node(prev), next);
        }
        ListNode::<T>::set_prev(<T as mutable_page::ListNode>::list_node(element), std::ptr::null_mut::<T>());
        ListNode::<T>::set_next(<T as mutable_page::ListNode>::list_node(element), std::ptr::null_mut::<T>());
        (*this).size = (*this).size.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { (*this).front }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut T { (*this).back }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn add_first_element(this: *mut Self, element: *mut T)
    where
        T: mutable_page::ListNode,
    {
        ListNode::<T>::set_prev(<T as mutable_page::ListNode>::list_node(element), std::ptr::null_mut::<T>());
        ListNode::<T>::set_next(<T as mutable_page::ListNode>::list_node(element), std::ptr::null_mut::<T>());
        (*this).front = element;
        (*this).back = element;
    }

    #[inline]
    pub unsafe fn insert_after(this: *mut Self, element: *mut T, other: *mut T)
    where
        T: mutable_page::ListNode,
    {
        let other_next = ListNode::<T>::next(<T as mutable_page::ListNode>::list_node(other));
        ListNode::<T>::set_next(<T as mutable_page::ListNode>::list_node(element), other_next);
        ListNode::<T>::set_prev(<T as mutable_page::ListNode>::list_node(element), other);
        ListNode::<T>::set_next(<T as mutable_page::ListNode>::list_node(other), element);
        if !other_next.is_null() {
            ListNode::<T>::set_prev(<T as mutable_page::ListNode>::list_node(other_next), element);
        } else {
            (*this).back = element;
        }
    }

    #[inline]
    pub unsafe fn insert_before(this: *mut Self, element: *mut T, other: *mut T)
    where
        T: mutable_page::ListNode,
    {
        let other_prev = ListNode::<T>::prev(<T as mutable_page::ListNode>::list_node(other));
        ListNode::<T>::set_next(<T as mutable_page::ListNode>::list_node(element), other);
        ListNode::<T>::set_prev(<T as mutable_page::ListNode>::list_node(element), other_prev);
        ListNode::<T>::set_prev(<T as mutable_page::ListNode>::list_node(other), element);
        if !other_prev.is_null() {
            ListNode::<T>::set_next(<T as mutable_page::ListNode>::list_node(other_prev), element);
        } else {
            (*this).front = element;
        }
    }
}

impl List<MutablePage> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            front: exchange::<*mut MutablePage, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).front,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            back: exchange::<*mut MutablePage, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).back,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            size: exchange::<usize, i32, i32>(&raw mut (*other).size, 0),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).front = exchange::<*mut MutablePage, *mut *mut rt::c_void, *mut rt::c_void>(
            &raw mut (*other).front,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).back = exchange::<*mut MutablePage, *mut *mut rt::c_void, *mut rt::c_void>(
            &raw mut (*other).back,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).size = exchange::<usize, i32, i32>(&raw mut (*other).size, 0);
        this
    }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const MutablePage { (*this).front }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const MutablePage { (*this).back }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListNode<T> {
    pub next: *mut T,
    pub prev: *mut T,
}

impl<T: Copy> ListNode<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { next: std::ptr::null_mut::<T>(), prev: std::ptr::null_mut::<T>() };
        Self::initialize(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut T { (*this).next }

    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut T { (*this).prev }

    #[inline]
    pub unsafe fn next_const(self) -> *const T { self.next }

    #[inline]
    pub unsafe fn initialize(this: *mut Self) {
        (*this).next = std::ptr::null_mut::<T>();
        (*this).prev = std::ptr::null_mut::<T>();
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut T) { (*this).next = next; }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, prev: *mut T) { (*this).prev = prev; }
}
