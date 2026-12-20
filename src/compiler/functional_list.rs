// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/functional-list.h

use crate::experimental::redline::fast::scope::New;
use crate::src::base::logging::check_gt_3;
use crate::src::compiler::branch_elimination::{Eq, Ne};
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizerConstraint;
use crate::src::zone::zone::Zone;

/// A generic stack implemented with a singly-linked list, which results in an
/// O(1) copy operation. It can be used to model immutable lists like those in
/// functional languages. Compared to typical functional lists, this also caches
/// the length of the list in each node.
/// Note: The underlying implementation is mutable, so if you want to use this as
/// an immutable list, make sure to create a copy by passing it by value and
/// operate on the copy.
/// TODO(turbofan): Use this implementation also for RedundancyElimination.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList<A> {
    pub elements: *mut FunctionalListCons<A>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalListCons<A> {
    pub top: A,
    pub rest: *mut FunctionalListCons<A>,
    pub size: usize,
}

impl<A: Copy> FunctionalListCons<A> {
    #[inline]
    pub unsafe fn new(top: A, rest: *mut Self) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { (*rest).size } else { 0 }) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalListIterator<A> {
    pub current: *mut FunctionalListCons<A>,
}

impl<A: Copy> FunctionalListIterator<A> {
    #[inline]
    pub unsafe fn new(cur: *mut FunctionalListCons<A>) -> Self { Self { current: cur } }

    #[inline]
    pub unsafe fn deref(self) -> *const A { &raw const (*self.current).top }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).current = (*(*this).current).rest;
        this
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }
}

impl<A: Copy> FunctionalList<A> {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements: std::ptr::null_mut::<FunctionalListCons<A>>() } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool
    where
        A: Ne,
    {
        if self.size() != other.size() {
            return false;
        }
        let mut it = self.begin();
        let mut other_it = other.begin();
        loop {
            if it.eq(other_it) {
                return true;
            }
            if <A as Ne>::ne(it.deref(), other_it.deref()) {
                return false;
            }
            FunctionalListIterator::<A>::inc(&raw mut it);
            FunctionalListIterator::<A>::inc(&raw mut other_it);
        }
    }

    #[inline]
    pub unsafe fn ne_functional_list(self, other: Self) -> bool
    where
        A: Ne,
    {
        !self.eq(other)
    }

    #[inline]
    pub unsafe fn front(self) -> *const A { &raw const (*self.elements).top }

    #[inline]
    pub unsafe fn rest(self) -> Self {
        let mut result = self;
        Self::drop_front(&raw mut result);
        result
    }

    #[inline]
    pub unsafe fn drop_front(this: *mut Self) {
        check_gt_3!((*this).size(), 0, c"Size() > 0");
        (*this).elements = (*(*this).elements).rest;
    }

    #[inline]
    pub unsafe fn push_front(this: *mut Self, a: A, zone: *mut Zone) {
        (*this).elements = Zone::make::<FunctionalListCons<A>>(zone, FunctionalListCons::<A>::new(a, (*this).elements));
    }

    /// If {hint} happens to be exactly what we want to allocate, avoid allocation
    /// by reusing {hint}.
    #[inline]
    pub unsafe fn push_front_with_hint(this: *mut Self, a: A, zone: *mut Zone, hint: Self)
    where
        A: Eq + Ne,
    {
        if hint.size() == (*this).size().wrapping_add(1)
            && <A as Eq>::eq(hint.front(), &raw const a)
            && hint.rest().eq(*this)
        {
            *this = hint;
        } else {
            Self::push_front(this, a, zone);
        }
    }

    #[inline]
    pub unsafe fn size(self) -> usize { if !self.elements.is_null() { (*self.elements).size } else { 0 } }

    #[inline]
    pub unsafe fn begin(self) -> FunctionalListIterator<A> { FunctionalListIterator::<A>::new(self.elements) }

    #[inline]
    pub unsafe fn end(self) -> FunctionalListIterator<A> {
        FunctionalListIterator::<A>::new(std::ptr::null_mut::<FunctionalListCons<A>>())
    }
}

impl<T: Copy> FunctionalList<FunctionalList<T>> {
    #[inline]
    pub unsafe fn eq_functional_list_functional_list(self, other: Self) -> bool
    where
        T: Ne,
    {
        if self.size() != other.size() {
            return false;
        }
        let mut it = self.begin();
        let mut other_it = other.begin();
        loop {
            if it.eq(other_it) {
                return true;
            }
            if (*it.deref()).ne_functional_list(*other_it.deref()) {
                return false;
            }
            FunctionalListIterator::<FunctionalList<T>>::inc(&raw mut it);
            FunctionalListIterator::<FunctionalList<T>>::inc(&raw mut other_it);
        }
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool
    where
        T: Ne,
    {
        !self.eq_functional_list_functional_list(other)
    }
}

impl FunctionalList<LoopVariableOptimizerConstraint> {
    /// Drop elements until the current stack is equal to the tail shared with
    /// {other}. The shared tail must not only be equal, but also refer to the
    /// same memory.
    #[inline]
    pub unsafe fn reset_to_common_ancestor(this: *mut Self, mut other: Self) {
        while other.size() > (*this).size() {
            Self::drop_front(&raw mut other);
        }
        while other.size() < (*this).size() {
            Self::drop_front(this);
        }
        while (*this).elements != other.elements {
            Self::drop_front(this);
            Self::drop_front(&raw mut other);
        }
    }
}

impl<A: Copy> New for FunctionalList<A> {
    #[inline(always)]
    unsafe fn new() -> Self { FunctionalList::<A>::new() }
}
