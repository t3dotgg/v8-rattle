// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/list.h

use crate::lib::utility::exchange;
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::list_unittest::TestChunk;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct List<T> {
    pub front: Ptr<T>,
    pub back: Ptr<T>,
    pub size: usize,
}

impl<T: Copy> List<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { front: Ptr::null(), back: Ptr::null(), size: 0 } }

    #[inline]
    pub unsafe fn push_back(&self, element: Ptr<T>)
    where
        Self: InsertAfter<T> + AddFirstElement<T>,
    {
        // DCHECK(!element->list_node().next());
        // DCHECK(!element->list_node().prev());
        if !self.back.is_null() {
            // DCHECK(front);
            <Self as InsertAfter<T>>::insert_after(self, element, self.back);
        } else {
            <Self as AddFirstElement<T>>::add_first_element(self, element);
        }
        self.m().size = self.size.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn push_front(&self, element: Ptr<T>)
    where
        Self: InsertBefore<T> + AddFirstElement<T>,
    {
        // DCHECK(!element->list_node().next());
        // DCHECK(!element->list_node().prev());
        if !self.front.is_null() {
            // DCHECK(back);
            <Self as InsertBefore<T>>::insert_before(self, element, self.front);
        } else {
            <Self as AddFirstElement<T>>::add_first_element(self, element);
        }
        self.m().size = self.size.wrapping_add(1);
    }

    #[inline]
    // DCHECK_EQ(size == 0, !front);
    // DCHECK_EQ(size == 0, !back);
    pub unsafe fn empty(&self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn front_mut(&self) -> Ptr<T> { self.front }

    #[inline]
    pub unsafe fn back_mut(&self) -> Ptr<T> { self.back }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }
}

impl List<MutablePage> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            front: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.front.p(), Ptr::to(&mut Ptr::null())),
            back: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.back.p(), Ptr::to(&mut Ptr::null())),
            size: exchange(other.size.p(), 0),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().front = exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.front.p(), Ptr::to(&mut Ptr::null()));
        self.m().back = exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.back.p(), Ptr::to(&mut Ptr::null()));
        self.m().size = exchange(other.size.p(), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn remove(&self, element: Ptr<MutablePage>) {
        // DCHECK(Contains(element));
        if self.back == element {
            self.m().back = element.list_node().prev();
        }
        if self.front == element {
            self.m().front = element.list_node().next_mut();
        }
        let next = element.list_node().next_mut();
        let prev = element.list_node().prev();
        if !next.is_null() {
            next.list_node().set_prev(prev);
        }
        if !prev.is_null() {
            prev.list_node().set_next(next);
        }
        element.list_node().set_prev(Ptr::null());
        element.list_node().set_next(Ptr::null());
        self.m().size = self.size.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn front(&self) -> Ptr<MutablePage> { self.front }

    #[inline]
    pub unsafe fn back(&self) -> Ptr<MutablePage> { self.back }

    #[inline]
    pub unsafe fn add_first_element(&self, element: Ptr<MutablePage>) {
        // DCHECK(!back);
        // DCHECK(!front);
        // DCHECK(!element->list_node().next());
        // DCHECK(!element->list_node().prev());
        element.list_node().set_prev(Ptr::null());
        element.list_node().set_next(Ptr::null());
        self.m().front = element;
        self.m().back = element;
    }

    #[inline]
    pub unsafe fn insert_after(&self, element: Ptr<MutablePage>, other: Ptr<MutablePage>) {
        let other_next = other.list_node().next_mut();
        element.list_node().set_next(other_next);
        element.list_node().set_prev(other);
        other.list_node().set_next(element);
        if !other_next.is_null() {
            other_next.list_node().set_prev(element);
        } else {
            self.m().back = element;
        }
    }

    #[inline]
    pub unsafe fn insert_before(&self, element: Ptr<MutablePage>, other: Ptr<MutablePage>) {
        let other_prev = other.list_node().prev();
        element.list_node().set_next(other);
        element.list_node().set_prev(other_prev);
        other.list_node().set_prev(element);
        if !other_prev.is_null() {
            other_prev.list_node().set_next(element);
        } else {
            self.m().front = element;
        }
    }
}

pub trait AddFirstElement<T>: Sized {
    unsafe fn add_first_element(&self, element: Ptr<T>);
}

pub trait InsertAfter<T>: Sized {
    unsafe fn insert_after(&self, element: Ptr<T>, other: Ptr<T>);
}

pub trait InsertBefore<T>: Sized {
    unsafe fn insert_before(&self, element: Ptr<T>, other: Ptr<T>);
}

rt::forward!(List<MutablePage> as AddFirstElement<MutablePage>: add_first_element(&self, element: Ptr<MutablePage>) = Self::add_first_element);
#[cfg(feature = "unittests")]
rt::forward!(List<TestChunk> as AddFirstElement<TestChunk>: add_first_element(&self, element: Ptr<TestChunk>) = Self::add_first_element);
rt::forward!(List<MutablePage> as InsertAfter<MutablePage>: insert_after(&self, element: Ptr<MutablePage>, other: Ptr<MutablePage>) = Self::insert_after);
#[cfg(feature = "unittests")]
rt::forward!(List<TestChunk> as InsertAfter<TestChunk>: insert_after(&self, element: Ptr<TestChunk>, other: Ptr<TestChunk>) = Self::insert_after);
rt::forward!(List<MutablePage> as InsertBefore<MutablePage>: insert_before(&self, element: Ptr<MutablePage>, other: Ptr<MutablePage>) = Self::insert_before);
#[cfg(feature = "unittests")]
rt::forward!(List<TestChunk> as InsertBefore<TestChunk>: insert_before(&self, element: Ptr<TestChunk>, other: Ptr<TestChunk>) = Self::insert_before);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListNode<T> {
    pub next: Ptr<T>,
    pub prev: Ptr<T>,
}

impl<T: Copy> ListNode<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { next: Ptr::null(), prev: Ptr::null() };
        this.initialize();
        this
    }

    #[inline]
    pub unsafe fn next_mut(&self) -> Ptr<T> { self.next }

    #[inline]
    pub unsafe fn prev(&self) -> Ptr<T> { self.prev }

    #[inline]
    pub unsafe fn next(self) -> Ptr<T> { self.next }

    #[inline]
    pub unsafe fn initialize(&self) {
        self.m().next = Ptr::null();
        self.m().prev = Ptr::null();
    }

    #[inline]
    pub unsafe fn set_next(&self, next: Ptr<T>) { self.m().next = next; }

    #[inline]
    pub unsafe fn set_prev(&self, prev: Ptr<T>) { self.m().prev = prev; }
}
