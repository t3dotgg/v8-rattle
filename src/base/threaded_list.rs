// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/threaded-list.h

use crate::src::ast::ast::{UnresolvedNext, VariableProxy};
use crate::src::base::flags::Eq;
use crate::src::parsing::parser::ParserFormalParametersParameter;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::Inc;
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::threaded_list_unittest::ThreadedListTestNode;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{cmp_eq_impl_ptr, cmp_eq_impl_ptr_3, v8_fatal};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ThreadedListTraits<T> {
    #[inline]
    pub unsafe fn next(t: *mut T) -> *mut *mut T
    where
        T: Next,
    {
        <T as Next>::next(t)
    }
}

pub trait Next: Sized {
    unsafe fn next(this: *mut Self) -> *mut *mut Self;
}

impl<T: Copy> NextWithThreadedListTestNode<T> for ThreadedListTraits<T>
where
    T: Next,
{
    #[inline(always)]
    unsafe fn next(t: *mut T) -> *mut *mut T { ThreadedListTraits::<T>::next(t) }
}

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
    pub head: *mut T,
    /// We need to ensure a valid `tail` even when using a
    /// const Iterator.
    pub tail: *mut *mut T,
    pub _of: PhantomData<TLTraits>,
}

pub type UnresolvedList = ThreadedListBase<VariableProxy, UnresolvedNext>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBaseIterator<T, TLTraits = ThreadedListTraits<T>> {
    pub entry: *mut *mut T,
    pub _of: PhantomData<TLTraits>,
}

impl<T: Copy, TLTraits: Copy> ThreadedListBaseIterator<T, TLTraits> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        (*this).entry = <TLTraits as NextWithThreadedListTestNode<T>>::next(*(*this).entry);
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut *mut T { (*this).entry }

    #[inline]
    pub unsafe fn with_entry(entry: *mut *mut T) -> Self { Self { entry, _of: PhantomData } }
}

impl<T: Copy> ThreadedListBaseIterator<T> {
    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut T { *(*this).entry }
}

impl ThreadedListBaseIterator<VariableProxy, UnresolvedNext> {
    #[inline]
    pub unsafe fn new() -> Self { Self { entry: ptr::null_mut(), _of: PhantomData } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBaseConstIterator<T, TLTraits = ThreadedListTraits<T>> {
    pub entry: *const *mut T,
    pub _of: PhantomData<TLTraits>,
}

impl<T: Copy, TLTraits: Copy> ThreadedListBaseConstIterator<T, TLTraits> {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        (*this).entry = <TLTraits as NextWithThreadedListTestNode<T>>::next(*(*this).entry);
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    #[inline]
    pub unsafe fn new(entry: *const *mut T) -> Self { Self { entry, _of: PhantomData } }
}

impl ThreadedListBaseConstIterator<ParserFormalParametersParameter> {
    #[inline]
    pub unsafe fn deref(self) -> *const ParserFormalParametersParameter { *self.entry }
}

impl<T: Copy, TLTraits: Copy> ThreadedListBase<T, TLTraits> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).head = ptr::null_mut();
        (*this).tail = &raw mut (*this).head;
    }

    #[inline]
    pub unsafe fn add(this: *mut Self, v: *mut T)
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        Self::ensure_valid_tail(this);
        // DCHECK_NULL(*tail);
        // DCHECK_NULL(*TLTraits::next(v));
        *(*this).tail = v;
        (*this).tail = <TLTraits as NextWithThreadedListTestNode<T>>::next(v);
        // Check that only one element was added (and that hasn't created a cycle).
        // DCHECK_NULL(*tail);
    }

    #[inline]
    pub unsafe fn drop_head(this: *mut Self)
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        // DCHECK_NOT_NULL(head);
        let old_head = (*this).head;
        (*this).head = *<TLTraits as NextWithThreadedListTestNode<T>>::next((*this).head);
        if (*this).head.is_null() {
            (*this).tail = &raw mut (*this).head;
        }
        *<TLTraits as NextWithThreadedListTestNode<T>>::next(old_head) = ptr::null_mut();
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, list: *mut Self) {
        if Self::is_empty(list) {
            return;
        }
        Self::ensure_valid_tail(this);
        *(*this).tail = (*list).head;
        (*this).tail = (*list).tail;
        Self::clear(list);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).head = ptr::null_mut();
        (*this).tail = &raw mut (*this).head;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).head = (*other).head;
        (*this).tail = if !(*other).head.is_null() { (*other).tail } else { &raw mut (*this).head };
        this
    }

    #[inline]
    pub unsafe fn remove(this: *mut Self, v: *mut T) -> bool
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        let mut current = Self::first(this);
        if current == v {
            Self::drop_head(this);
            return true;
        }
        Self::ensure_valid_tail(this);
        while !current.is_null() {
            let next = *<TLTraits as NextWithThreadedListTestNode<T>>::next(current);
            if next == v {
                *<TLTraits as NextWithThreadedListTestNode<T>>::next(current) =
                    *<TLTraits as NextWithThreadedListTestNode<T>>::next(next);
                *<TLTraits as NextWithThreadedListTestNode<T>>::next(next) = ptr::null_mut();
                if <TLTraits as NextWithThreadedListTestNode<T>>::next(next) == (*this).tail {
                    (*this).tail = <TLTraits as NextWithThreadedListTestNode<T>>::next(current);
                }
                return true;
            }
            current = next;
        }
        false
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> ThreadedListBaseIterator<T, TLTraits> {
        ThreadedListBaseIterator::with_entry(&raw mut (*this).head)
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> ThreadedListBaseIterator<T, TLTraits> {
        Self::ensure_valid_tail(this);
        ThreadedListBaseIterator::with_entry((*this).tail)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> ThreadedListBaseConstIterator<T, TLTraits> {
        ThreadedListBaseConstIterator::new(&raw const (*this).head)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> ThreadedListBaseConstIterator<T, TLTraits> {
        Self::ensure_valid_tail(this);
        ThreadedListBaseConstIterator::new((*(this as *mut Self)).tail)
    }

    /// Rewinds the list's tail to the reset point, i.e., cutting of the rest of
    /// the list, including the reset_point.
    #[inline]
    pub unsafe fn rewind(this: *mut Self, reset_point: ThreadedListBaseIterator<T, TLTraits>) {
        (*this).tail = reset_point.entry;
        *(*this).tail = ptr::null_mut();
    }

    /// Moves the tail of the from_list, starting at the from_location, to the end
    /// of this list.
    #[inline]
    pub unsafe fn move_tail(
        this: *mut Self,
        from_list: *mut Self,
        mut from_location: ThreadedListBaseIterator<T, TLTraits>,
    ) {
        if !Self::end_mut(from_list).eq(from_location) {
            // DCHECK_NULL(*tail);
            *(*this).tail = *ThreadedListBaseIterator::deref(&raw mut from_location);
            (*this).tail = (*from_list).tail;
            Self::rewind(from_list, from_location);
        }
    }

    /// Removes the element at `it`, and returns a new iterator pointing to the
    /// element following the removed element (if `it` was pointing to the last
    /// element, then `end()` is returned). The head and the tail are updated. `it`
    /// should not be `end()`. Iterators that are currently on the same element as
    /// `it` are invalidated. Other iterators are not affected. If the last element
    /// is removed, existing `end()` iterators will be invalidated.
    #[inline]
    pub unsafe fn remove_at(
        this: *mut Self,
        it: ThreadedListBaseIterator<T, TLTraits>,
    ) -> ThreadedListBaseIterator<T, TLTraits>
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        if *it.entry == (*this).head {
            Self::drop_head(this);
            Self::begin_mut(this)
        } else if (*this).tail == <TLTraits as NextWithThreadedListTestNode<T>>::next(*it.entry) {
            (*this).tail = it.entry;
            *it.entry = ptr::null_mut();
            Self::end_mut(this)
        } else {
            let old_entry = *it.entry;
            *it.entry = *<TLTraits as NextWithThreadedListTestNode<T>>::next(*it.entry);
            *<TLTraits as NextWithThreadedListTestNode<T>>::next(old_entry) = ptr::null_mut();
            ThreadedListBaseIterator::<T, TLTraits>::with_entry(it.entry)
        }
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head.is_null() }

    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut T { (*this).head }

    /// Slow. For testing purposes.
    #[inline]
    pub unsafe fn length_for_test(this: *mut Self) -> i32
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        let mut result: i32 = 0;
        let mut t = Self::begin_mut(this);
        while !{
            let a = Self::end_mut(this);
            t.eq(a)
        } {
            result = result.wrapping_add(1);
            ThreadedListBaseIterator::<T, TLTraits>::inc(&raw mut t);
        }
        result
    }

    #[inline]
    pub unsafe fn at_for_test(this: *mut Self, mut i: i32) -> *mut T
    where
        TLTraits: NextWithThreadedListTestNode<T>,
    {
        let mut t = Self::begin_mut(this);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            ThreadedListBaseIterator::<T, TLTraits>::inc(&raw mut t);
        }
        *ThreadedListBaseIterator::deref(&raw mut t)
    }

    #[inline]
    // DCHECK_EQ(*tail, nullptr);
    pub unsafe fn ensure_valid_tail(this: *const Self) {}
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn begin_mut_variable_proxy(this: *mut Self) -> ThreadedListBaseIterator<VariableProxy, UnresolvedNext> {
        ThreadedListBaseIterator::with_entry(UnresolvedNext::start(&raw mut (*this).head))
    }
}

#[cfg(feature = "unittests")]
impl<TLTraits: Copy> ThreadedListBase<ThreadedListTestNode, TLTraits> {
    #[inline]
    pub unsafe fn verify(this: *const Self) -> bool
    where
        TLTraits: NextWithThreadedListTestNode<ThreadedListTestNode>,
    {
        let mut last = Self::first(this);
        if last.is_null() {
            let _cmp = cmp_eq_impl_ptr_3(&raw const (*this).head, (*(this as *mut Self)).tail);
            rt::check!(_cmp, v8_fatal, c"&head_ == tail_");
        } else {
            while !(*<TLTraits as NextWithThreadedListTestNode<ThreadedListTestNode>>::next(last)).is_null() {
                last = *<TLTraits as NextWithThreadedListTestNode<ThreadedListTestNode>>::next(last);
            }
            let _cmp = cmp_eq_impl_ptr(
                <TLTraits as NextWithThreadedListTestNode<ThreadedListTestNode>>::next(last),
                (*(this as *mut Self)).tail,
            );
            rt::check!(_cmp, v8_fatal, c"TLTraits::next(last) == tail_");
        }
        true
    }
}

pub trait NextWithThreadedListTestNode<T>: Sized {
    unsafe fn next(t: *mut T) -> *mut *mut T;
}

impl<T: Copy, TLTraits: Copy> Inc for ThreadedListBaseIterator<T, TLTraits>
where
    TLTraits: NextWithThreadedListTestNode<T>,
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { ThreadedListBaseIterator::<T, TLTraits>::inc(this) }
}

impl<T: Copy, TLTraits: Copy> Eq<ThreadedListBaseIterator<T, TLTraits>> for ThreadedListBaseIterator<T, TLTraits> {
    #[inline(always)]
    unsafe fn eq(this: Self, other: Self) -> bool { ThreadedListBaseIterator::<T, TLTraits>::eq(this, other) }
}
