// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use std::ptr;
use crate::lib::utility::exchange;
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
    pub unsafe fn new() -> Self { Self { front: ptr::null_mut(), back: ptr::null_mut(), size: 0 } }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, element: *mut T)
    where
        T: ListNode_2,
    {
        // DCHECK(!element->list_node().next());
        // DCHECK(!element->list_node().prev());
        if !(*this).back.is_null() {
            // DCHECK(front);
            Self::insert_after(this, element, (*this).back);
        } else {
            Self::add_first_element(this, element);
        }
        (*this).size = (*this).size.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, element: *mut T)
    where
        T: ListNode_2,
    {
        // DCHECK(!element->list_node().next());
        // DCHECK(!element->list_node().prev());
        if !(*this).front.is_null() {
            // DCHECK(back);
            Self::insert_before(this, element, (*this).front);
        } else {
            Self::add_first_element(this, element);
        }
        (*this).size = (*this).size.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, element: *mut T)
    where
        T: ListNode_2,
    {
        // DCHECK(Contains(element));
        if (*this).back == element {
            (*this).back = ListNode::prev(<T as ListNode_2>::list_node(element));
        }
        if (*this).front == element {
            (*this).front = ListNode::next_mut(<T as ListNode_2>::list_node(element));
        }
        let next = ListNode::next_mut(<T as ListNode_2>::list_node(element));
        let prev = ListNode::prev(<T as ListNode_2>::list_node(element));
        if !next.is_null() {
            ListNode::set_prev(<T as ListNode_2>::list_node(next), prev);
        }
        if !prev.is_null() {
            ListNode::set_next(<T as ListNode_2>::list_node(prev), next);
        }
        ListNode::set_prev(<T as ListNode_2>::list_node(element), ptr::null_mut());
        ListNode::set_next(<T as ListNode_2>::list_node(element), ptr::null_mut());
        (*this).size = (*this).size.wrapping_sub(1);
    }

    #[inline]
    // DCHECK_EQ(size == 0, !front);
    // DCHECK_EQ(size == 0, !back);
    pub unsafe fn empty(this: *const Self) -> bool { (*this).size == 0 }

    #[inline]
    pub unsafe fn front_mut(this: *mut Self) -> *mut T { (*this).front }

    #[inline]
    pub unsafe fn back_mut(this: *mut Self) -> *mut T { (*this).back }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn add_first_element(this: *mut Self, element: *mut T)
    where
        T: ListNode_2,
    {
        // DCHECK(!back);
        // DCHECK(!front);
        // DCHECK(!element->list_node().next());
        // DCHECK(!element->list_node().prev());
        ListNode::set_prev(<T as ListNode_2>::list_node(element), ptr::null_mut());
        ListNode::set_next(<T as ListNode_2>::list_node(element), ptr::null_mut());
        (*this).front = element;
        (*this).back = element;
    }

    #[inline]
    pub unsafe fn insert_after(this: *mut Self, element: *mut T, other: *mut T)
    where
        T: ListNode_2,
    {
        let other_next = ListNode::next_mut(<T as ListNode_2>::list_node(other));
        ListNode::set_next(<T as ListNode_2>::list_node(element), other_next);
        ListNode::set_prev(<T as ListNode_2>::list_node(element), other);
        ListNode::set_next(<T as ListNode_2>::list_node(other), element);
        if !other_next.is_null() {
            ListNode::set_prev(<T as ListNode_2>::list_node(other_next), element);
        } else {
            (*this).back = element;
        }
    }

    #[inline]
    pub unsafe fn insert_before(this: *mut Self, element: *mut T, other: *mut T)
    where
        T: ListNode_2,
    {
        let other_prev = ListNode::prev(<T as ListNode_2>::list_node(other));
        ListNode::set_next(<T as ListNode_2>::list_node(element), other);
        ListNode::set_prev(<T as ListNode_2>::list_node(element), other_prev);
        ListNode::set_prev(<T as ListNode_2>::list_node(other), element);
        if !other_prev.is_null() {
            ListNode::set_next(<T as ListNode_2>::list_node(other_prev), element);
        } else {
            (*this).front = element;
        }
    }
}

impl List<MutablePage> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            front: exchange::<*mut MutablePage, _, *mut *mut rt::c_void>(
                &raw mut (*other).front,
                &mut ptr::null_mut::<rt::c_void>(),
            ),
            back: exchange::<*mut MutablePage, _, *mut *mut rt::c_void>(
                &raw mut (*other).back,
                &mut ptr::null_mut::<rt::c_void>(),
            ),
            size: exchange(&raw mut (*other).size, 0),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).front =
            exchange::<_, _, *mut *mut rt::c_void>(&raw mut (*other).front, &mut ptr::null_mut::<rt::c_void>());
        (*this).back =
            exchange::<_, _, *mut *mut rt::c_void>(&raw mut (*other).back, &mut ptr::null_mut::<rt::c_void>());
        (*this).size = exchange(&raw mut (*other).size, 0);
        this
    }

    #[inline]
    pub unsafe fn front(this: *const Self) -> *const MutablePage { (*this).front }

    #[inline]
    pub unsafe fn back(this: *const Self) -> *const MutablePage { (*this).back }
}

pub trait ListNode_2: Sized {
    unsafe fn list_node(this: *mut Self) -> *mut ListNode<Self>;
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
        let mut this = Self { next: ptr::null_mut(), prev: ptr::null_mut() };
        Self::initialize(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn next_mut(this: *mut Self) -> *mut T { (*this).next }

    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut T { (*this).prev }

    #[inline]
    pub unsafe fn next(self) -> *const T { self.next }

    #[inline]
    pub unsafe fn initialize(this: *mut Self) {
        (*this).next = ptr::null_mut();
        (*this).prev = ptr::null_mut();
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut T) { (*this).next = next; }

    #[inline]
    pub unsafe fn set_prev(this: *mut Self, prev: *mut T) { (*this).prev = prev; }
}
