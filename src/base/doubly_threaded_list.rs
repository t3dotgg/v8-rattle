// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/doubly-threaded-list.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableEntry, SnapshotTableKey};
use crate::src::handles::traced_handles::{
    GetListNode, OverallListTraits, TracedNodeBlock, TracedNodeBlockBaseListTraits, UsableListTraits,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::doubly_threaded_list_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTestBasicTestTestTestBodyElem, DoublyThreadedListTestIteratorTestTestTestBodyElem,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTraits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DoublyThreadedListTraits<*mut T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn prev(t: *mut T) -> *mut *mut *mut T
    where
        T: doubly_threaded_list_unittest::Prev,
    {
        <T as doubly_threaded_list_unittest::Prev>::prev(t)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn next(t: *mut T) -> *mut *mut T
    where
        T: doubly_threaded_list_unittest::Next,
    {
        <T as doubly_threaded_list_unittest::Next>::next(t)
    }

    #[inline]
    pub unsafe fn non_empty(t: *mut T) -> bool { !t.is_null() }
}

pub trait Prev<T>: Sized {
    unsafe fn prev(tnb: T) -> *mut *mut T;
}

#[cfg(feature = "unittests")]
impl<T: Copy> Prev<*mut T> for DoublyThreadedListTraits<*mut T>
where
    T: doubly_threaded_list_unittest::Prev,
{
    #[inline(always)]
    unsafe fn prev(t: *mut T) -> *mut *mut *mut T { DoublyThreadedListTraits::<*mut T>::prev(t) }
}

pub trait Next<T>: Sized {
    unsafe fn next(tnb: T) -> *mut T;
}

#[cfg(feature = "unittests")]
impl<T: Copy> Next<*mut T> for DoublyThreadedListTraits<*mut T>
where
    T: doubly_threaded_list_unittest::Next,
{
    #[inline(always)]
    unsafe fn next(t: *mut T) -> *mut *mut T { DoublyThreadedListTraits::<*mut T>::next(t) }
}

pub trait NonEmpty<T>: Sized {
    unsafe fn non_empty(tnb: T) -> bool;
}

impl<T: Copy> NonEmpty<*mut T> for DoublyThreadedListTraits<*mut T> {
    #[inline(always)]
    unsafe fn non_empty(t: *mut T) -> bool { DoublyThreadedListTraits::<*mut T>::non_empty(t) }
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
    pub _of: std::marker::PhantomData<DTLTraits>,
}

#[cfg(feature = "unittests")]
pub type DoublyThreadedListTestBodyElem = DoublyThreadedList<
    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
>;

#[cfg(feature = "unittests")]
pub type DoublyThreadedListTestBodyElem_2 = DoublyThreadedList<
    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
>;

/// Since C++17, it is possible to have a sentinel end-iterator that is not an
/// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListEndIterator<T, DTLTraits> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, DTLTraits)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListIterator<T, DTLTraits> {
    pub curr: T,
    pub _of: std::marker::PhantomData<DTLTraits>,
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedListIterator<T, DTLTraits> {
    #[inline]
    pub unsafe fn new(head: T) -> Self { Self { curr: head, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> T { (*this).curr }

    #[inline]
    pub unsafe fn inc<U: Copy>(this: *mut Self) -> *mut Self
    where
        U: Next<T>,
    {
        (*this).curr = *<U as Next<T>>::next((*this).curr);
        this
    }

    #[inline]
    pub unsafe fn eq(this: *mut Self, p1: DoublyThreadedListEndIterator<T, DTLTraits>) -> bool
    where
        DTLTraits: NonEmpty<T>,
    {
        !<DTLTraits as NonEmpty<T>>::non_empty((*this).curr)
    }
}

impl<DTLTraits: Copy> DoublyThreadedListIterator<*mut TracedNodeBlock, DTLTraits> {
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        DTLTraits: GetListNode,
    {
        let tmp = *this;
        Self::inc::<TracedNodeBlockBaseListTraits<DTLTraits>>(this);
        tmp
    }

    #[inline]
    pub unsafe fn eq_2(this: *mut Self, p1: DoublyThreadedListEndIterator<*mut TracedNodeBlock, DTLTraits>) -> bool {
        !TracedNodeBlockBaseListTraits::<DTLTraits>::non_empty((*this).curr)
    }
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedList<*mut T, DTLTraits> {
    /// Removes `x` from the list. Iterators that are currently on `x` are
    /// invalidated. To remove while iterating, use remove_at.
    #[inline]
    pub unsafe fn remove<U: Copy>(x: *mut T)
    where
        U: Prev<*mut T> + Next<*mut T> + NonEmpty<*mut T>,
    {
        if (*<U as Prev<*mut T>>::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = <U as Prev<*mut T>>::prev(x);
        let next = <U as Next<*mut T>>::next(x);
        **prev = *next;
        if <U as NonEmpty<*mut T>>::non_empty(*next) {
            *<U as Prev<*mut T>>::prev(*next) = *prev;
        }
        *<U as Prev<*mut T>>::prev(x) = std::ptr::null_mut::<*mut T>();
        *<U as Next<*mut T>>::next(x) = std::ptr::null_mut::<T>();
    }

    #[inline]
    pub unsafe fn new_2() -> Self { Self { head: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn empty<U: Copy>(this: *const Self) -> bool
    where
        U: NonEmpty<*mut T>,
    {
        !<U as NonEmpty<*mut T>>::non_empty((*this).head)
    }
}

impl<T: Copy, DTLTraits: Copy>
    DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>
{
    #[inline]
    pub unsafe fn remove_op_index(x: SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>)
    where
        DTLTraits: Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
            + Next<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
            + NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>,
    {
        if (*<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = <DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(x);
        let next = <DTLTraits as Next<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::next(x);
        **prev = *next;
        if <DTLTraits as NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::non_empty(*next) {
            *<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(*next) = *prev;
        }
        *<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev(x) =
            std::ptr::null_mut::<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>();
        *<DTLTraits as Next<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::next(x) =
            SnapshotTableKey::<OpIndex, T, SnapshotTableEntry<OpIndex, T>>::new();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            head: SnapshotTableKey::<OpIndex, T, SnapshotTableEntry<OpIndex, T>>::new(),
            _of: std::marker::PhantomData,
        }
    }

    /// Defining move constructor so that when resizing container, the prev pointer
    /// of the next(head) doesn't point to the old head but rather to the new
    /// one.
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        DTLTraits: NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
            + Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>,
    {
        (*this).head = SnapshotTableKey::<OpIndex, T, SnapshotTableEntry<OpIndex, T>>::new();
        (*this).head = (*other).head;
        if <DTLTraits as NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::non_empty(
            (*this).head,
        ) {
            *<DTLTraits as Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>>::prev((*this).head) =
                &raw mut (*this).head;
        }
        (*other).head = SnapshotTableKey::<OpIndex, T, SnapshotTableEntry<OpIndex, T>>::new();
    }
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedList<T, DTLTraits> {
    /// Add `x` at the beginning of the list. `x` will not be visible to any
    /// existing iterator. Does not invalidate any existing iterator.
    #[inline]
    pub unsafe fn push_front<U: Copy>(this: *mut Self, x: T)
    where
        U: Next<T> + Prev<T> + NonEmpty<T>,
    {
        *<U as Next<T>>::next(x) = (*this).head;
        *<U as Prev<T>>::prev(x) = &raw mut (*this).head;
        if <U as NonEmpty<T>>::non_empty((*this).head) {
            *<U as Prev<T>>::prev((*this).head) = <U as Next<T>>::next(x);
        }
        (*this).head = x;
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedListIterator<T, DTLTraits> {
        DoublyThreadedListIterator::<T, DTLTraits>::new((*this).head)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedListEndIterator<T, DTLTraits> {
        DoublyThreadedListEndIterator::<T, DTLTraits> { _empty: 0, _of: std::marker::PhantomData }
    }

    /// Removes the element at `it`, and make `it` point to the next element.
    /// Iterators on the same element as `it` are invalidated. Other iterators are
    /// not affected.
    #[inline]
    pub unsafe fn remove_at<U: Copy, V: Copy>(
        this: *mut Self,
        it: *mut DoublyThreadedListIterator<T, DTLTraits>,
    ) -> DoublyThreadedListIterator<T, DTLTraits>
    where
        U: Next<T>,
        Self: Remove<T, V>,
    {
        let curr = DoublyThreadedListIterator::<T, DTLTraits>::deref(it);
        let next = *<U as Next<T>>::next(curr);
        <Self as Remove<T, V>>::remove(curr);
        DoublyThreadedListIterator::new(next)
    }
}

impl<DTLTraits: Copy> DoublyThreadedList<*mut TracedNodeBlock, DTLTraits> {
    #[inline]
    pub unsafe fn front(this: *const Self) -> *mut TracedNodeBlock {
        DoublyThreadedListIterator::<*mut TracedNodeBlock, DTLTraits>::deref(&mut Self::begin(this))
    }
}

impl DoublyThreadedList<*mut TracedNodeBlock, OverallListTraits> {
    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::remove::<TracedNodeBlockBaseListTraits<OverallListTraits>>(Self::front(this));
    }
}

impl DoublyThreadedList<*mut TracedNodeBlock, UsableListTraits> {
    #[inline]
    pub unsafe fn contains(this: *const Self, needle: *mut TracedNodeBlock) -> bool {
        let in_use = TracedNodeBlockBaseListTraits::<UsableListTraits>::in_use(needle);
        in_use
    }
}

#[cfg(feature = "unittests")]
pub type DoublyThreadedListEndIteratorTestBodyElem = DoublyThreadedListEndIterator<
    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
>;

#[cfg(feature = "unittests")]
pub type DoublyThreadedListIteratorTestBodyElem_2 = DoublyThreadedListIterator<
    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
>;

#[cfg(feature = "unittests")]
pub type DoublyThreadedListIteratorTestBodyElem = DoublyThreadedListIterator<
    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
>;

pub trait Remove<T, U>: Sized {
    unsafe fn remove(x: T);
}

impl<T: Copy, DTLTraits: Copy, U: Copy> Remove<*mut T, U> for DoublyThreadedList<*mut T, DTLTraits>
where
    U: Prev<*mut T> + Next<*mut T> + NonEmpty<*mut T>,
{
    #[inline(always)]
    unsafe fn remove(x: *mut T) { DoublyThreadedList::<*mut T, DTLTraits>::remove::<U>(x) }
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
        DoublyThreadedList::<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>::remove_op_index(
            x,
        )
    }
}

impl<T: Copy, DTLTraits: Copy>
    ConstructCopy<
        *mut DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>,
        0,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        0,
    > for DoublyThreadedList<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>
where
    DTLTraits: NonEmpty<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>
        + Prev<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) {
        DoublyThreadedList::<SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>, DTLTraits>::construct_move(
            this, other,
        )
    }
}
