// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/functional-list.h

use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizer_Constraint;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::copies::base::logging::CmpGTImpl_usize_i32;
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
    pub elements_: *mut FunctionalList_Cons<A>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_Cons<A> {
    pub top: A,
    pub rest: *mut FunctionalList_Cons<A>,
    pub size: usize,
}

impl<A: Copy> FunctionalList_Cons<A> {
    #[inline]
    pub unsafe fn new(top: A, rest: *mut Self) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { (*rest).size } else { 0 }) }
    }
}

impl<A: Copy> FunctionalList<A> {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: std::ptr::null_mut::<FunctionalList_Cons<A>>() } }

    #[inline]
    pub unsafe fn Front(self) -> *const A { &raw const (*self.elements_).top }

    #[inline]
    pub unsafe fn Rest(self) -> Self {
        let mut result = self;
        Self::DropFront(&raw mut result);
        result
    }

    #[inline]
    pub unsafe fn DropFront(this: *mut Self) {
        let _cmp = CmpGTImpl_usize_i32((*this).Size(), 0);
        rt::check!(_cmp, V8_Fatal, c"Size() > 0");
        (*this).elements_ = (*(*this).elements_).rest;
    }

    #[inline]
    pub unsafe fn PushFront(this: *mut Self, a: A, zone: *mut Zone) {
        (*this).elements_ = Zone::internal_New_T_102_41a51::<FunctionalList_Cons<A>>(
            zone,
            FunctionalList_Cons::<A>::new(a, (*this).elements_),
        );
    }

    #[inline]
    pub unsafe fn Size(self) -> usize { if !self.elements_.is_null() { (*self.elements_).size } else { 0 } }

    #[inline]
    pub unsafe fn begin(self) -> FunctionalList_iterator<A> { FunctionalList_iterator::<A>::new(self.elements_) }

    #[inline]
    pub unsafe fn end(self) -> FunctionalList_iterator<A> {
        FunctionalList_iterator::<A>::new(std::ptr::null_mut::<FunctionalList_Cons<A>>())
    }
}

impl FunctionalList<BranchCondition> {
    #[inline]
    pub unsafe fn op_eq_FunctionalList_BranchCondition_ref(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it = self.begin();
        let mut other_it = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if BranchCondition::op_ne(it.op_deref(), other_it.op_deref()) {
                return false;
            }
            FunctionalList_iterator::<BranchCondition>::op_inc(&raw mut it);
            FunctionalList_iterator::<BranchCondition>::op_inc(&raw mut other_it);
        }
    }

    #[inline]
    pub unsafe fn op_ne_FunctionalList_BranchCondition_ref(self, other: Self) -> bool {
        !self.op_eq_FunctionalList_BranchCondition_ref(other)
    }

    /// If {hint} happens to be exactly what we want to allocate, avoid allocation
    /// by reusing {hint}.
    #[inline]
    pub unsafe fn PushFront_BranchCondition(this: *mut Self, a: BranchCondition, zone: *mut Zone, hint: Self) {
        if hint.Size() == (*this).Size().wrapping_add(1)
            && BranchCondition::op_eq(hint.Front(), &raw const a)
            && hint.Rest().op_eq_FunctionalList_BranchCondition_ref(*this)
        {
            *this = hint;
        } else {
            Self::PushFront(this, a, zone);
        }
    }
}

impl FunctionalList<FunctionalList<BranchCondition>> {
    #[inline]
    pub unsafe fn op_eq_FunctionalList_FunctionalList_BranchCondition_ref(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it = self.begin();
        let mut other_it = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if (*it.op_deref()).op_ne_FunctionalList_BranchCondition_ref(*other_it.op_deref()) {
                return false;
            }
            FunctionalList_iterator::<FunctionalList<BranchCondition>>::op_inc(&raw mut it);
            FunctionalList_iterator::<FunctionalList<BranchCondition>>::op_inc(&raw mut other_it);
        }
    }

    #[inline]
    pub unsafe fn op_ne_FunctionalList_FunctionalList_BranchCondition_ref(self, other: Self) -> bool {
        !self.op_eq_FunctionalList_FunctionalList_BranchCondition_ref(other)
    }
}

impl FunctionalList<FunctionalList<NodeWithType>> {
    #[inline]
    pub unsafe fn op_eq_FunctionalList_FunctionalList_NodeWithType_ref(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it = self.begin();
        let mut other_it = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if (*it.op_deref()).op_ne_FunctionalList_NodeWithType_ref(*other_it.op_deref()) {
                return false;
            }
            FunctionalList_iterator::<FunctionalList<NodeWithType>>::op_inc(&raw mut it);
            FunctionalList_iterator::<FunctionalList<NodeWithType>>::op_inc(&raw mut other_it);
        }
    }

    #[inline]
    pub unsafe fn op_ne_FunctionalList_FunctionalList_NodeWithType_ref(self, other: Self) -> bool {
        !self.op_eq_FunctionalList_FunctionalList_NodeWithType_ref(other)
    }
}

impl FunctionalList<LoopVariableOptimizer_Constraint> {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it = self.begin();
        let mut other_it = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if LoopVariableOptimizer_Constraint::op_ne(it.op_deref(), other_it.op_deref()) {
                return false;
            }
            FunctionalList_iterator::<LoopVariableOptimizer_Constraint>::op_inc(&raw mut it);
            FunctionalList_iterator::<LoopVariableOptimizer_Constraint>::op_inc(&raw mut other_it);
        }
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    /// Drop elements until the current stack is equal to the tail shared with
    /// {other}. The shared tail must not only be equal, but also refer to the
    /// same memory.
    #[inline]
    pub unsafe fn ResetToCommonAncestor(this: *mut Self, mut other: Self) {
        while other.Size() > (*this).Size() {
            Self::DropFront(&raw mut other);
        }
        while other.Size() < (*this).Size() {
            Self::DropFront(this);
        }
        while (*this).elements_ != other.elements_ {
            Self::DropFront(this);
            Self::DropFront(&raw mut other);
        }
    }
}

impl FunctionalList<NodeWithType> {
    #[inline]
    pub unsafe fn op_eq_FunctionalList_NodeWithType_ref(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it = self.begin();
        let mut other_it = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if NodeWithType::op_ne(it.op_deref(), other_it.op_deref()) {
                return false;
            }
            FunctionalList_iterator::<NodeWithType>::op_inc(&raw mut it);
            FunctionalList_iterator::<NodeWithType>::op_inc(&raw mut other_it);
        }
    }

    #[inline]
    pub unsafe fn op_ne_FunctionalList_NodeWithType_ref(self, other: Self) -> bool {
        !self.op_eq_FunctionalList_NodeWithType_ref(other)
    }

    #[inline]
    pub unsafe fn PushFront_NodeWithType(this: *mut Self, a: NodeWithType, zone: *mut Zone, hint: Self) {
        if hint.Size() == (*this).Size().wrapping_add(1)
            && NodeWithType::op_eq(hint.Front(), &raw const a)
            && hint.Rest().op_eq_FunctionalList_NodeWithType_ref(*this)
        {
            *this = hint;
        } else {
            Self::PushFront(this, a, zone);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_iterator<A> {
    pub current_: *mut FunctionalList_Cons<A>,
}

impl<A: Copy> FunctionalList_iterator<A> {
    #[inline]
    pub unsafe fn new(cur: *mut FunctionalList_Cons<A>) -> Self { Self { current_: cur } }

    #[inline]
    pub unsafe fn op_deref(self) -> *const A { &raw const (*self.current_).top }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*(*this).current_).rest;
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}
