// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/doubly-threaded-list.h

use std::marker::PhantomData;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableEntry, SnapshotTableKey};
use crate::src::handles::traced_handles::{
    GetListNode, OverallListTraits, TracedNodeBlock, TracedNodeBlockBaseListTraits, UsableListTraits,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTestBasicTestTestTestBodyElem, DoublyThreadedListTestIteratorTestTestTestBodyElem,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTraits<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> DoublyThreadedListTraits<Ptr<T>> {
    #[inline]
    pub unsafe fn non_empty(t: Ptr<T>) -> bool { !t.is_null() }
}

#[cfg(feature = "unittests")]
rt::forward!(DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>> as Prev<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>: prev(t: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>) -> Ptr<Ptr<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>> = Self::prev);
#[cfg(feature = "unittests")]
rt::forward!(DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>> as Prev<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>: prev(t: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>) -> Ptr<Ptr<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>> = Self::prev);
#[cfg(feature = "unittests")]
rt::forward!(DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>> as Next<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>: next(t: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>) -> Ptr<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>> = Self::next);
#[cfg(feature = "unittests")]
rt::forward!(DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>> as Next<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>: next(t: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>) -> Ptr<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>> = Self::next);

impl<T: Copy> NonEmpty<Ptr<T>> for DoublyThreadedListTraits<Ptr<T>> {
    #[inline(always)]
    unsafe fn non_empty(t: Ptr<T>) -> bool { DoublyThreadedListTraits::<Ptr<T>>::non_empty(t) }
}

/// `DoublyThreadedList` is an intrusive doubly-linked list that threads through
/// its nodes, somewhat like `v8::base::ThreadedList`.
///
/// Of interest is the fact that instead of having regular next/prev pointers,
/// nodes have a regular "next" pointer, but their "prev" pointer contains the
/// address of the "next" of the previous element. This way, removing an element
/// doesn't require special treatment for the head of the list, and does not
/// even require to know the head of the list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList<T, DTLTraits> {
    pub head: T,
    pub _of: PhantomData<DTLTraits>,
}

/// Since C++17, it is possible to have a sentinel end-iterator that is not an
/// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListEndIterator<T, DTLTraits> {
    pub _empty: u8,
    pub _of: PhantomData<(T, DTLTraits)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListIterator<T, DTLTraits> {
    pub curr: T,
    pub _of: PhantomData<DTLTraits>,
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedListIterator<T, DTLTraits> {
    #[inline]
    pub unsafe fn new(head: T) -> Self { Self { curr: head, _of: PhantomData } }

    #[inline]
    pub unsafe fn deref(&self) -> T { self.curr }

    #[inline]
    pub unsafe fn inc<U: Copy>(&self) -> Ptr<Self>
    where
        U: Next<T>,
    {
        // DCHECK(DTLTraits::non_empty(curr));
        self.m().curr = *<U as Next<T>>::next(self.curr);
        self.p()
    }

    #[inline]
    pub unsafe fn eq(&self, p1: DoublyThreadedListEndIterator<T, DTLTraits>) -> bool
    where
        DTLTraits: NonEmpty<T>,
    {
        !<DTLTraits as NonEmpty<T>>::non_empty(self.curr)
    }
}

impl<DTLTraits: Copy> DoublyThreadedListIterator<Ptr<TracedNodeBlock>, DTLTraits> {
    #[inline]
    pub unsafe fn post_inc(&self, p1: i32) -> Self
    where
        DTLTraits: GetListNode,
    {
        // DCHECK(DTLTraits::non_empty(curr));
        let tmp = *self;
        self.inc::<TracedNodeBlockBaseListTraits<DTLTraits>>();
        tmp
    }

    #[inline]
    pub unsafe fn eq_2(&self, p1: DoublyThreadedListEndIterator<Ptr<TracedNodeBlock>, DTLTraits>) -> bool {
        !TracedNodeBlockBaseListTraits::<DTLTraits>::non_empty(self.curr)
    }
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedList<Ptr<T>, DTLTraits> {
    /// Removes `x` from the list. Iterators that are currently on `x` are
    /// invalidated. To remove while iterating, use remove_at.
    #[inline]
    pub unsafe fn remove<U: Copy>(x: Ptr<T>)
    where
        U: Prev<Ptr<T>> + Next<Ptr<T>> + NonEmpty<Ptr<T>>,
    {
        if (*<U as Prev<Ptr<T>>>::prev(x)).is_null() {
            // DCHECK(empty(*DTLTraits::next(x)));
            // {x} already removed from the list.
            return;
        }
        let prev = <U as Prev<Ptr<T>>>::prev(x);
        let next = <U as Next<Ptr<T>>>::next(x);
        *(*prev).m() = *next;
        if <U as NonEmpty<Ptr<T>>>::non_empty(*next) {
            *<U as Prev<Ptr<T>>>::prev(*next).m() = *prev;
        }
        *<U as Prev<Ptr<T>>>::prev(x).m() = Ptr::null();
        *<U as Next<Ptr<T>>>::next(x).m() = Ptr::null();
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { head: Ptr::null(), _of: PhantomData } }

    #[inline]
    pub unsafe fn empty<U: Copy>(&self) -> bool
    where
        U: NonEmpty<Ptr<T>>,
    {
        !<U as NonEmpty<Ptr<T>>>::non_empty(self.head)
    }
}

impl<T: Copy, DTLTraits: Copy>
    DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>
{
    #[inline]
    pub unsafe fn remove(x: SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>)
    where
        DTLTraits: Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
            + Next<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
            + NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>,
    {
        if (*<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(x)).is_null() {
            // DCHECK(empty(*DTLTraits::next(x)));
            // {x} already removed from the list.
            return;
        }
        let prev = <DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(x);
        let next = <DTLTraits as Next<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::next(x);
        *(*prev).m() = *next;
        if <DTLTraits as NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::non_empty(*next) {
            *<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(*next).m() = *prev;
        }
        *<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(x).m() = Ptr::null();
        *<DTLTraits as Next<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::next(x).m() =
            SnapshotTableKey::new();
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { head: SnapshotTableKey::new(), _of: PhantomData } }

    /// Defining move constructor so that when resizing container, the prev pointer
    /// of the next(head) doesn't point to the old head but rather to the new
    /// one.
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        DTLTraits: NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
            + Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>,
    {
        self.m().head = SnapshotTableKey::<OpIndex, T, SnapshotTableEntry<OpIndex, T>>::new();
        self.m().head = other.head;
        if <DTLTraits as NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::non_empty(self.head) {
            *<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(self.head).m() =
                self.head.p();
        }
        other.m().head = SnapshotTableKey::<OpIndex, T, SnapshotTableEntry<OpIndex, T>>::new();
    }
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedList<T, DTLTraits> {
    /// Add `x` at the beginning of the list. `x` will not be visible to any
    /// existing iterator. Does not invalidate any existing iterator.
    #[inline]
    pub unsafe fn push_front<U: Copy>(&self, x: T)
    where
        U: Next<T> + Prev<T> + NonEmpty<T>,
    {
        // DCHECK(empty(*DTLTraits::next(x)));
        // DCHECK_EQ(*DTLTraits::prev(x), nullptr);
        *<U as Next<T>>::next(x).m() = self.head;
        *<U as Prev<T>>::prev(x).m() = self.head.p();
        if <U as NonEmpty<T>>::non_empty(self.head) {
            *<U as Prev<T>>::prev(self.head).m() = <U as Next<T>>::next(x);
        }
        self.m().head = x;
    }

    #[inline]
    pub unsafe fn begin(&self) -> DoublyThreadedListIterator<T, DTLTraits> {
        DoublyThreadedListIterator::new(self.head)
    }

    #[inline]
    pub unsafe fn end(&self) -> DoublyThreadedListEndIterator<T, DTLTraits> {
        DoublyThreadedListEndIterator::<T, DTLTraits> { _empty: 0, _of: PhantomData }
    }

    /// Removes the element at `it`, and make `it` point to the next element.
    /// Iterators on the same element as `it` are invalidated. Other iterators are
    /// not affected.
    #[inline]
    pub unsafe fn remove_at<U: Copy, V: Copy>(
        &self,
        it: Ptr<DoublyThreadedListIterator<T, DTLTraits>>,
    ) -> DoublyThreadedListIterator<T, DTLTraits>
    where
        U: Next<T>,
        Self: Remove<T, V>,
    {
        // DCHECK(DTLTraits::non_empty(it.curr));
        let curr = (*it).deref();
        let next = *<U as Next<T>>::next(curr);
        <Self as Remove<T, V>>::remove(curr);
        DoublyThreadedListIterator::new(next)
    }
}

impl<DTLTraits: Copy> DoublyThreadedList<Ptr<TracedNodeBlock>, DTLTraits> {
    #[inline]
    // DCHECK(!empty());
    pub unsafe fn front(&self) -> Ptr<TracedNodeBlock> { (*Ptr::to(&mut self.begin())).deref() }
}

impl DoublyThreadedList<Ptr<TracedNodeBlock>, OverallListTraits> {
    #[inline]
    pub unsafe fn pop_front(&self) {
        // DCHECK(!empty());
        Self::remove::<TracedNodeBlockBaseListTraits<OverallListTraits>>(self.front());
    }
}

impl DoublyThreadedList<Ptr<TracedNodeBlock>, UsableListTraits> {
    #[inline]
    pub unsafe fn contains(&self, needle: Ptr<TracedNodeBlock>) -> bool {
        let in_use = TracedNodeBlockBaseListTraits::<UsableListTraits>::in_use(needle);
        // DCHECK_EQ(in_use, contains_slow(needle));
        in_use
    }
}

pub trait Next<T>: Sized {
    unsafe fn next(tnb: T) -> Ptr<T>;
}

pub trait NonEmpty<T>: Sized {
    unsafe fn non_empty(tnb: T) -> bool;
}

pub trait Prev<T>: Sized {
    unsafe fn prev(tnb: T) -> Ptr<Ptr<T>>;
}

impl<T: Copy, DTLTraits: Copy, U: Copy> Remove<Ptr<T>, U> for DoublyThreadedList<Ptr<T>, DTLTraits>
where
    U: Prev<Ptr<T>> + Next<Ptr<T>> + NonEmpty<Ptr<T>>,
{
    #[inline(always)]
    unsafe fn remove(x: Ptr<T>) { DoublyThreadedList::<Ptr<T>, DTLTraits>::remove::<U>(x) }
}

impl<T: Copy, DTLTraits: Copy> Remove<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, ()>
    for DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>
where
    DTLTraits: Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
        + Next<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
        + NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>,
{
    #[inline(always)]
    unsafe fn remove(x: SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>) {
        DoublyThreadedList::<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>::remove(x)
    }
}

pub trait Remove<T, U>: Sized {
    unsafe fn remove(x: T);
}
