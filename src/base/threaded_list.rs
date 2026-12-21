// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/threaded-list.h

use crate::src::ast::ast::{Declaration, SloppyBlockFunctionStatement, UnresolvedNext, VariableProxy};
use crate::src::ast::variables::Variable;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameStateAlternatives;
use crate::src::maglev::maglev_ir::{InlinedAllocation, Phi};
use crate::src::parsing::parser::ParserFormalParametersParameter;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::threaded_list_unittest::ThreadedListTestNode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::check_eq;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl ThreadedListTraits<Declaration> {
    #[inline]
    pub unsafe fn next(t: Ptr<Declaration>) -> Ptr<Ptr<Declaration>> { t.next() }
}

impl ThreadedListTraits<ParserFormalParametersParameter> {
    #[inline]
    pub unsafe fn next(t: Ptr<ParserFormalParametersParameter>) -> Ptr<Ptr<ParserFormalParametersParameter>> {
        t.next()
    }
}

impl ThreadedListTraits<SloppyBlockFunctionStatement> {
    #[inline]
    pub unsafe fn next(t: Ptr<SloppyBlockFunctionStatement>) -> Ptr<Ptr<SloppyBlockFunctionStatement>> { t.next() }
}

impl ThreadedListTraits<Variable> {
    #[inline]
    pub unsafe fn next(t: Ptr<Variable>) -> Ptr<Ptr<Variable>> { t.next() }
}

impl ThreadedListTraits<InlinedAllocation> {
    #[inline]
    pub unsafe fn next(t: Ptr<InlinedAllocation>) -> Ptr<Ptr<InlinedAllocation>> { t.next() }
}

impl ThreadedListTraits<MergePointInterpreterFrameStateAlternatives> {
    #[inline]
    pub unsafe fn next(
        t: Ptr<MergePointInterpreterFrameStateAlternatives>,
    ) -> Ptr<Ptr<MergePointInterpreterFrameStateAlternatives>> {
        t.next()
    }
}

impl ThreadedListTraits<Phi> {
    #[inline]
    pub unsafe fn next(t: Ptr<Phi>) -> Ptr<Ptr<Phi>> { t.next() }
}

#[cfg(feature = "unittests")]
rt::forward!(ThreadedListTraits<ThreadedListTestNode> as Next<ThreadedListTestNode>: next(t: Ptr<ThreadedListTestNode>) -> Ptr<Ptr<ThreadedListTestNode>> = Self::next);
rt::forward!(ThreadedListTraits<Declaration> as Next<Declaration>: next(t: Ptr<Declaration>) -> Ptr<Ptr<Declaration>> = Self::next);
rt::forward!(ThreadedListTraits<ParserFormalParametersParameter> as Next<ParserFormalParametersParameter>: next(t: Ptr<ParserFormalParametersParameter>) -> Ptr<Ptr<ParserFormalParametersParameter>> = Self::next);
rt::forward!(ThreadedListTraits<SloppyBlockFunctionStatement> as Next<SloppyBlockFunctionStatement>: next(t: Ptr<SloppyBlockFunctionStatement>) -> Ptr<Ptr<SloppyBlockFunctionStatement>> = Self::next);
rt::forward!(ThreadedListTraits<Variable> as Next<Variable>: next(t: Ptr<Variable>) -> Ptr<Ptr<Variable>> = Self::next);
rt::forward!(ThreadedListTraits<InlinedAllocation> as Next<InlinedAllocation>: next(t: Ptr<InlinedAllocation>) -> Ptr<Ptr<InlinedAllocation>> = Self::next);
rt::forward!(ThreadedListTraits<MergePointInterpreterFrameStateAlternatives> as Next<MergePointInterpreterFrameStateAlternatives>: next(t: Ptr<MergePointInterpreterFrameStateAlternatives>) -> Ptr<Ptr<MergePointInterpreterFrameStateAlternatives>> = Self::next);
rt::forward!(ThreadedListTraits<Phi> as Next<Phi>: next(t: Ptr<Phi>) -> Ptr<Ptr<Phi>> = Self::next);

/// Represents a linked list that threads through the nodes in the linked list.
/// Entries in the list are pointers to nodes. By default nodes need to have a
/// T** next() method that returns the location where the next value is stored.
/// The kSupportsUnsafeInsertion flag defines whether the list supports insertion
/// of new elements into the list by just rewiring the next pointers without
/// updating the list object itself. Such an insertion might invalidate the
/// pointer to list tail and thus requires additional steps to recover the
/// pointer to the tail.
/// The default can be overwritten by providing a ThreadedTraits class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase<T, TLTraits = ThreadedListTraits<T>> {
    pub head: Ptr<T>,
    /// We need to ensure a valid `tail` even when using a
    /// const Iterator.
    pub tail: Ptr<Ptr<T>>,
    pub _of: PhantomData<TLTraits>,
}

pub type UnresolvedList = ThreadedListBase<VariableProxy, UnresolvedNext>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBaseIterator<T, TLTraits = ThreadedListTraits<T>> {
    pub entry: Ptr<Ptr<T>>,
    pub _of: PhantomData<TLTraits>,
}

impl<T: Copy, TLTraits: Copy> ThreadedListBaseIterator<T, TLTraits> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self>
    where
        TLTraits: Next<T>,
    {
        self.m().entry = <TLTraits as Next<T>>::next(*self.entry);
        self.p()
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Ptr<T>> { self.entry }

    #[inline]
    pub unsafe fn with_entry(entry: Ptr<Ptr<T>>) -> Self { Self { entry, _of: PhantomData } }
}

impl<T: Copy> ThreadedListBaseIterator<T> {
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<T> { *self.entry }
}

impl ThreadedListBaseIterator<VariableProxy, UnresolvedNext> {
    #[inline]
    pub unsafe fn new() -> Self { Self { entry: Ptr::null(), _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBaseConstIterator<T, TLTraits = ThreadedListTraits<T>> {
    pub entry: Ptr<Ptr<T>>,
    pub _of: PhantomData<TLTraits>,
}

impl<T: Copy, TLTraits: Copy> ThreadedListBaseConstIterator<T, TLTraits> {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self>
    where
        TLTraits: Next<T>,
    {
        self.m().entry = <TLTraits as Next<T>>::next(*self.entry);
        self.p()
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    #[inline]
    pub unsafe fn new(entry: Ptr<Ptr<T>>) -> Self { Self { entry, _of: PhantomData } }
}

impl ThreadedListBaseConstIterator<ParserFormalParametersParameter> {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<ParserFormalParametersParameter> { *self.entry }
}

impl<T: Copy, TLTraits: Copy> ThreadedListBase<T, TLTraits> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().head = Ptr::null();
        self.m().tail = self.head.p();
    }

    #[inline]
    pub unsafe fn add(&self, v: Ptr<T>)
    where
        TLTraits: Next<T>,
    {
        self.ensure_valid_tail();
        // DCHECK_NULL(*tail);
        // DCHECK_NULL(*TLTraits::next(v));
        *self.tail.m() = v;
        self.m().tail = <TLTraits as Next<T>>::next(v);
        // Check that only one element was added (and that hasn't created a cycle).
        // DCHECK_NULL(*tail);
    }

    #[inline]
    pub unsafe fn drop_head(&self)
    where
        TLTraits: Next<T>,
    {
        // DCHECK_NOT_NULL(head);
        let old_head = self.head;
        self.m().head = *<TLTraits as Next<T>>::next(self.head);
        if self.head.is_null() {
            self.m().tail = self.head.p();
        }
        *<TLTraits as Next<T>>::next(old_head).m() = Ptr::null();
    }

    #[inline]
    pub unsafe fn append(&self, list: Ptr<Self>) {
        if list.is_empty() {
            return;
        }
        self.ensure_valid_tail();
        *self.tail.m() = list.head;
        self.m().tail = list.tail;
        list.clear();
    }

    #[inline]
    pub unsafe fn clear(&self) {
        self.m().head = Ptr::null();
        self.m().tail = self.head.p();
    }

    #[inline]
    pub unsafe fn remove(&self, v: Ptr<T>) -> bool
    where
        TLTraits: Next<T>,
    {
        let mut current = self.first();
        if current == v {
            self.drop_head();
            return true;
        }
        self.ensure_valid_tail();
        while !current.is_null() {
            let next = *<TLTraits as Next<T>>::next(current);
            if next == v {
                *<TLTraits as Next<T>>::next(current).m() = *<TLTraits as Next<T>>::next(next);
                *<TLTraits as Next<T>>::next(next).m() = Ptr::null();
                if <TLTraits as Next<T>>::next(next) == self.tail {
                    self.m().tail = <TLTraits as Next<T>>::next(current);
                }
                return true;
            }
            current = next;
        }
        false
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> ThreadedListBaseIterator<T, TLTraits> {
        ThreadedListBaseIterator::with_entry(self.head.p())
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> ThreadedListBaseIterator<T, TLTraits> {
        self.ensure_valid_tail();
        ThreadedListBaseIterator::with_entry(self.tail)
    }

    #[inline]
    pub unsafe fn begin(&self) -> ThreadedListBaseConstIterator<T, TLTraits> {
        ThreadedListBaseConstIterator::new(self.head.p())
    }

    #[inline]
    pub unsafe fn end(&self) -> ThreadedListBaseConstIterator<T, TLTraits> {
        self.ensure_valid_tail();
        ThreadedListBaseConstIterator::new(self.tail)
    }

    /// Rewinds the list's tail to the reset point, i.e., cutting of the rest of
    /// the list, including the reset_point.
    #[inline]
    pub unsafe fn rewind(&self, reset_point: ThreadedListBaseIterator<T, TLTraits>) {
        self.m().tail = reset_point.entry;
        *self.tail.m() = Ptr::null();
    }

    /// Moves the tail of the from_list, starting at the from_location, to the end
    /// of this list.
    #[inline]
    pub unsafe fn move_tail(&self, from_list: Ptr<Self>, from_location: ThreadedListBaseIterator<T, TLTraits>) {
        if !from_list.end_mut().eq(from_location) {
            // DCHECK_NULL(*tail);
            *self.tail.m() = *from_location.deref();
            self.m().tail = from_list.tail;
            from_list.rewind(from_location);
        }
    }

    /// Removes the element at `it`, and returns a new iterator pointing to the
    /// element following the removed element (if `it` was pointing to the last
    /// element, then `end()` is returned). The head and the tail are updated. `it`
    /// should not be `end()`. Iterators that are currently on the same element as
    /// `it` are invalidated. Other iterators are not affected. If the last element
    /// is removed, existing `end()` iterators will be invalidated.
    #[inline]
    pub unsafe fn remove_at(&self, it: ThreadedListBaseIterator<T, TLTraits>) -> ThreadedListBaseIterator<T, TLTraits>
    where
        TLTraits: Next<T>,
    {
        if *it.entry == self.head {
            self.drop_head();
            self.begin_mut()
        } else if self.tail == <TLTraits as Next<T>>::next(*it.entry) {
            self.m().tail = it.entry;
            *it.entry.m() = Ptr::null();
            self.end_mut()
        } else {
            let old_entry = *it.entry;
            *it.entry.m() = *<TLTraits as Next<T>>::next(*it.entry);
            *<TLTraits as Next<T>>::next(old_entry).m() = Ptr::null();
            ThreadedListBaseIterator::<T, TLTraits>::with_entry(it.entry)
        }
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.head.is_null() }

    #[inline]
    pub unsafe fn first(&self) -> Ptr<T> { self.head }

    /// Slow. For testing purposes.
    #[inline]
    pub unsafe fn length_for_test(&self) -> i32
    where
        TLTraits: Next<T>,
    {
        let mut result: i32 = 0;
        let t = self.begin_mut();
        while !{
            let a = self.end_mut();
            t.eq(a)
        } {
            result = result.wrapping_add(1);
            t.inc();
        }
        result
    }

    #[inline]
    pub unsafe fn at_for_test(&self, mut i: i32) -> Ptr<T>
    where
        TLTraits: Next<T>,
    {
        let t = self.begin_mut();
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            t.inc();
        }
        *t.deref()
    }

    #[inline]
    // DCHECK_EQ(*tail, nullptr);
    pub unsafe fn ensure_valid_tail(&self) {}
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn begin_mut_variable_proxy(&self) -> ThreadedListBaseIterator<VariableProxy, UnresolvedNext> {
        ThreadedListBaseIterator::with_entry(UnresolvedNext::start(self.head.p()))
    }
}

#[cfg(feature = "unittests")]
impl<TLTraits: Copy> ThreadedListBase<ThreadedListTestNode, TLTraits> {
    #[inline]
    pub unsafe fn verify(&self) -> bool
    where
        TLTraits: Next<ThreadedListTestNode>,
    {
        let mut last = self.first();
        if last.is_null() {
            check_eq!(self.head.p(), self.tail, c"&head_ == tail_");
        } else {
            while !(*<TLTraits as Next<ThreadedListTestNode>>::next(last)).is_null() {
                last = *<TLTraits as Next<ThreadedListTestNode>>::next(last);
            }
            check_eq!(
                <TLTraits as Next<ThreadedListTestNode>>::next(last),
                self.tail,
                c"TLTraits::next(last) == tail_"
            );
        }
        true
    }
}

pub trait Next<T>: Sized {
    unsafe fn next(t: Ptr<T>) -> Ptr<Ptr<T>>;
}
