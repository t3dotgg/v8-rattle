// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/functional-list.h

use crate::include::v8_maybe::New;
use crate::src::base::logging::check_gt_2;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizerConstraint;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub elements: Ptr<FunctionalListCons<A>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalListCons<A> {
    pub top: A,
    pub rest: Ptr<FunctionalListCons<A>>,
    pub size: usize,
}

impl<A: Copy> FunctionalListCons<A> {
    #[inline]
    pub unsafe fn new(top: A, rest: Ptr<Self>) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { rest.size } else { 0 }) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalListIterator<A> {
    pub current: Ptr<FunctionalListCons<A>>,
}

impl<A: Copy> FunctionalListIterator<A> {
    #[inline]
    pub unsafe fn new(cur: Ptr<FunctionalListCons<A>>) -> Self { Self { current: cur } }

    #[inline]
    pub unsafe fn deref(self) -> Ptr<A> { self.current.top.p() }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().current = self.current.rest;
        self.p()
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }
}

impl<A: Copy> FunctionalList<A> {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements: Ptr::null() } }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool
    where
        Self: Eq,
    {
        !<Self as Eq>::eq(&self, other)
    }

    #[inline]
    // DCHECK_GT(Size(), 0);
    pub unsafe fn front(self) -> Ptr<A> { self.elements.top.p() }

    #[inline]
    pub unsafe fn rest(self) -> Self {
        let result = self;
        result.drop_front();
        result
    }

    #[inline]
    pub unsafe fn drop_front(&self) {
        check_gt_2!(self.size(), 0, c"Size() > 0");
        self.m().elements = self.elements.rest;
    }

    #[inline]
    pub unsafe fn push_front(&self, a: A, zone: Ptr<Zone>) {
        self.m().elements = zone.make(FunctionalListCons::new(a, self.elements));
    }

    #[inline]
    pub unsafe fn size(self) -> usize { if !self.elements.is_null() { self.elements.size } else { 0 } }

    #[inline]
    pub unsafe fn begin(self) -> FunctionalListIterator<A> { FunctionalListIterator::new(self.elements) }

    #[inline]
    pub unsafe fn end(self) -> FunctionalListIterator<A> { FunctionalListIterator::new(Ptr::null()) }
}

impl FunctionalList<BranchCondition> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        if self.size() != other.size() {
            return false;
        }
        let it = self.begin();
        let other_it = other.begin();
        loop {
            if it.eq(other_it) {
                return true;
            }
            if (*it.deref()).ne(other_it.deref()) {
                return false;
            }
            it.inc();
            other_it.inc();
        }
    }

    /// If {hint} happens to be exactly what we want to allocate, avoid allocation
    /// by reusing {hint}.
    #[inline]
    pub unsafe fn push_front_with_hint(&self, a: BranchCondition, zone: Ptr<Zone>, hint: Self) {
        if hint.size() == self.size().wrapping_add(1) && (*hint.front()).eq(a.p()) && hint.rest().eq(*self) {
            *self.m() = hint;
        } else {
            self.push_front(a, zone);
        }
    }
}

impl<T: Copy> FunctionalList<FunctionalList<T>> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool
    where
        FunctionalList<T>: Eq,
    {
        if self.size() != other.size() {
            return false;
        }
        let it = self.begin();
        let other_it = other.begin();
        loop {
            if it.eq(other_it) {
                return true;
            }
            if (*it.deref()).ne(*other_it.deref()) {
                return false;
            }
            it.inc();
            other_it.inc();
        }
    }
}

impl FunctionalList<LoopVariableOptimizerConstraint> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        if self.size() != other.size() {
            return false;
        }
        let it = self.begin();
        let other_it = other.begin();
        loop {
            if it.eq(other_it) {
                return true;
            }
            if (*it.deref()).ne(other_it.deref()) {
                return false;
            }
            it.inc();
            other_it.inc();
        }
    }

    /// Drop elements until the current stack is equal to the tail shared with
    /// {other}. The shared tail must not only be equal, but also refer to the
    /// same memory.
    #[inline]
    pub unsafe fn reset_to_common_ancestor(&self, other: Self) {
        while other.size() > self.size() {
            other.drop_front();
        }
        while other.size() < self.size() {
            self.drop_front();
        }
        while self.elements != other.elements {
            self.drop_front();
            other.drop_front();
        }
    }
}

impl FunctionalList<NodeWithType> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        if self.size() != other.size() {
            return false;
        }
        let it = self.begin();
        let other_it = other.begin();
        loop {
            if it.eq(other_it) {
                return true;
            }
            if (*it.deref()).ne(other_it.deref()) {
                return false;
            }
            it.inc();
            other_it.inc();
        }
    }

    #[inline]
    pub unsafe fn push_front_with_hint(&self, a: NodeWithType, zone: Ptr<Zone>, hint: Self) {
        if hint.size() == self.size().wrapping_add(1) && (*hint.front()).eq(a.p()) && hint.rest().eq(*self) {
            *self.m() = hint;
        } else {
            self.push_front(a, zone);
        }
    }
}

impl<A: Copy> New for FunctionalList<A> {
    #[inline(always)]
    unsafe fn new() -> Self { FunctionalList::<A>::new() }
}

rt::forward!(FunctionalList<BranchCondition> as Eq: eq(self, other: Self) -> bool = Self::eq);

impl<T: Copy> Eq for FunctionalList<FunctionalList<T>>
where
    FunctionalList<T>: Eq,
{
    #[inline(always)]
    unsafe fn eq(&self, other: Self) -> bool { FunctionalList::<FunctionalList<T>>::eq(*self, other) }
}

rt::forward!(FunctionalList<LoopVariableOptimizerConstraint> as Eq: eq(self, other: Self) -> bool = Self::eq);
rt::forward!(FunctionalList<NodeWithType> as Eq: eq(self, other: Self) -> bool = Self::eq);

pub trait Eq: Sized {
    unsafe fn eq(&self, other: Self) -> bool;
}
