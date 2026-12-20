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

// A generic stack implemented with a singly-linked list, which results in an
// O(1) copy operation. It can be used to model immutable lists like those in
// functional languages. Compared to typical functional lists, this also caches
// the length of the list in each node.
// Note: The underlying implementation is mutable, so if you want to use this as
// an immutable list, make sure to create a copy by passing it by value and
// operate on the copy.
// TODO(turbofan): Use this implementation also for RedundancyElimination.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_BranchCondition {
    pub elements_: *mut FunctionalList_BranchCondition_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_FunctionalList_BranchCondition {
    pub elements_: *mut FunctionalList_FunctionalList_BranchCondition_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_FunctionalList_NodeWithType {
    pub elements_: *mut FunctionalList_FunctionalList_NodeWithType_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_Constraint {
    pub elements_: *mut FunctionalList_Constraint_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_NodeWithType {
    pub elements_: *mut FunctionalList_NodeWithType_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_BranchCondition_Cons {
    pub top: BranchCondition,
    pub rest: *mut FunctionalList_BranchCondition_Cons,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_FunctionalList_BranchCondition_Cons {
    pub top: FunctionalList_BranchCondition,
    pub rest: *mut FunctionalList_FunctionalList_BranchCondition_Cons,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_FunctionalList_NodeWithType_Cons {
    pub top: FunctionalList_NodeWithType,
    pub rest: *mut FunctionalList_FunctionalList_NodeWithType_Cons,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_Constraint_Cons {
    pub top: LoopVariableOptimizer_Constraint,
    pub rest: *mut FunctionalList_Constraint_Cons,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_NodeWithType_Cons {
    pub top: NodeWithType,
    pub rest: *mut FunctionalList_NodeWithType_Cons,
    pub size: usize,
}

impl FunctionalList_BranchCondition_Cons {
    #[inline]
    pub unsafe fn new(top: BranchCondition, rest: *mut Self) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { (*rest).size } else { 0 }) }
    }
}

impl FunctionalList_FunctionalList_BranchCondition_Cons {
    #[inline]
    pub unsafe fn new(top: FunctionalList_BranchCondition, rest: *mut Self) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { (*rest).size } else { 0 }) }
    }
}

impl FunctionalList_FunctionalList_NodeWithType_Cons {
    #[inline]
    pub unsafe fn new(top: FunctionalList_NodeWithType, rest: *mut Self) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { (*rest).size } else { 0 }) }
    }
}

impl FunctionalList_Constraint_Cons {
    #[inline]
    pub unsafe fn new(top: LoopVariableOptimizer_Constraint, rest: *mut Self) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { (*rest).size } else { 0 }) }
    }
}

impl FunctionalList_NodeWithType_Cons {
    #[inline]
    pub unsafe fn new(top: NodeWithType, rest: *mut Self) -> Self {
        Self { top, rest, size: 1usize.wrapping_add(if !rest.is_null() { (*rest).size } else { 0 }) }
    }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: std::ptr::null_mut::<FunctionalList_BranchCondition_Cons>() } }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { elements_: std::ptr::null_mut::<FunctionalList_FunctionalList_BranchCondition_Cons>() }
    }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { elements_: std::ptr::null_mut::<FunctionalList_FunctionalList_NodeWithType_Cons>() }
    }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: std::ptr::null_mut::<FunctionalList_Constraint_Cons>() } }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: std::ptr::null_mut::<FunctionalList_NodeWithType_Cons>() } }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it: FunctionalList_BranchCondition_iterator = self.begin();
        let mut other_it: FunctionalList_BranchCondition_iterator = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if BranchCondition::op_ne(it.op_deref(), other_it.op_deref()) {
                return false;
            }
            FunctionalList_BranchCondition_iterator::op_inc(&raw mut it);
            FunctionalList_BranchCondition_iterator::op_inc(&raw mut other_it);
        }
    }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it: FunctionalList_FunctionalList_BranchCondition_iterator = self.begin();
        let mut other_it: FunctionalList_FunctionalList_BranchCondition_iterator = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if (*it.op_deref()).op_ne(*other_it.op_deref()) {
                return false;
            }
            FunctionalList_FunctionalList_BranchCondition_iterator::op_inc(&raw mut it);
            FunctionalList_FunctionalList_BranchCondition_iterator::op_inc(&raw mut other_it);
        }
    }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it: FunctionalList_FunctionalList_NodeWithType_iterator = self.begin();
        let mut other_it: FunctionalList_FunctionalList_NodeWithType_iterator = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if (*it.op_deref()).op_ne(*other_it.op_deref()) {
                return false;
            }
            FunctionalList_FunctionalList_NodeWithType_iterator::op_inc(&raw mut it);
            FunctionalList_FunctionalList_NodeWithType_iterator::op_inc(&raw mut other_it);
        }
    }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it: FunctionalList_Constraint_iterator = self.begin();
        let mut other_it: FunctionalList_Constraint_iterator = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if LoopVariableOptimizer_Constraint::op_ne(it.op_deref(), other_it.op_deref()) {
                return false;
            }
            FunctionalList_Constraint_iterator::op_inc(&raw mut it);
            FunctionalList_Constraint_iterator::op_inc(&raw mut other_it);
        }
    }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        if self.Size() != other.Size() {
            return false;
        }
        let mut it: FunctionalList_NodeWithType_iterator = self.begin();
        let mut other_it: FunctionalList_NodeWithType_iterator = other.begin();
        loop {
            if it.op_eq(other_it) {
                return true;
            }
            if NodeWithType::op_ne(it.op_deref(), other_it.op_deref()) {
                return false;
            }
            FunctionalList_NodeWithType_iterator::op_inc(&raw mut it);
            FunctionalList_NodeWithType_iterator::op_inc(&raw mut other_it);
        }
    }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn Front(self) -> *const BranchCondition { &raw const (*self.elements_).top }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn Front(self) -> *const FunctionalList_BranchCondition { &raw const (*self.elements_).top }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn Front(self) -> *const FunctionalList_NodeWithType { &raw const (*self.elements_).top }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn Front(self) -> *const NodeWithType { &raw const (*self.elements_).top }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn Rest(self) -> Self {
        let mut result = self;
        Self::DropFront(&raw mut result);
        result
    }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn Rest(self) -> Self {
        let mut result = self;
        Self::DropFront(&raw mut result);
        result
    }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn DropFront(this: *mut Self) {
        let _cmp = CmpGTImpl_usize_i32((*this).Size(), 0);
        rt::check!(_cmp, V8_Fatal, c"Size() > 0");
        (*this).elements_ = (*(*this).elements_).rest;
    }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn DropFront(this: *mut Self) {
        let _cmp = CmpGTImpl_usize_i32((*this).Size(), 0);
        rt::check!(_cmp, V8_Fatal, c"Size() > 0");
        (*this).elements_ = (*(*this).elements_).rest;
    }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn DropFront(this: *mut Self) {
        let _cmp = CmpGTImpl_usize_i32((*this).Size(), 0);
        rt::check!(_cmp, V8_Fatal, c"Size() > 0");
        (*this).elements_ = (*(*this).elements_).rest;
    }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn DropFront(this: *mut Self) {
        let _cmp = CmpGTImpl_usize_i32((*this).Size(), 0);
        rt::check!(_cmp, V8_Fatal, c"Size() > 0");
        (*this).elements_ = (*(*this).elements_).rest;
    }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn DropFront(this: *mut Self) {
        let _cmp = CmpGTImpl_usize_i32((*this).Size(), 0);
        rt::check!(_cmp, V8_Fatal, c"Size() > 0");
        (*this).elements_ = (*(*this).elements_).rest;
    }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, mut a: BranchCondition, zone: *mut Zone) {
        (*this).elements_ = Zone::New_Cons_5311(zone, &raw mut a, &raw mut (*this).elements_);
    }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, mut a: FunctionalList_BranchCondition, zone: *mut Zone) {
        (*this).elements_ = Zone::New_Cons_f103(zone, &raw mut a, &raw mut (*this).elements_);
    }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, mut a: FunctionalList_NodeWithType, zone: *mut Zone) {
        (*this).elements_ = Zone::New_Cons_9c12(zone, &raw mut a, &raw mut (*this).elements_);
    }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, mut a: LoopVariableOptimizer_Constraint, zone: *mut Zone) {
        (*this).elements_ = Zone::New_Cons_Constraint_Cons_ptr_ref(zone, &raw mut a, &raw mut (*this).elements_);
    }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, mut a: NodeWithType, zone: *mut Zone) {
        (*this).elements_ = Zone::New_Cons_NodeWithType_Cons_ptr_ref(zone, &raw mut a, &raw mut (*this).elements_);
    }
}

impl FunctionalList_BranchCondition {
    // If {hint} happens to be exactly what we want to allocate, avoid allocation
    // by reusing {hint}.
    #[inline]
    pub unsafe fn PushFront_FunctionalList_BranchCondition(
        this: *mut Self,
        a: BranchCondition,
        zone: *mut Zone,
        hint: Self,
    ) {
        if hint.Size() == (*this).Size().wrapping_add(1)
            && BranchCondition::op_eq(hint.Front(), &raw const a)
            && hint.Rest().op_eq(*this)
        {
            *this = hint;
        } else {
            Self::PushFront(this, a, zone);
        }
    }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn PushFront_FunctionalList_NodeWithType(this: *mut Self, a: NodeWithType, zone: *mut Zone, hint: Self) {
        if hint.Size() == (*this).Size().wrapping_add(1)
            && NodeWithType::op_eq(hint.Front(), &raw const a)
            && hint.Rest().op_eq(*this)
        {
            *this = hint;
        } else {
            Self::PushFront(this, a, zone);
        }
    }
}

impl FunctionalList_Constraint {
    // Drop elements until the current stack is equal to the tail shared with
    // {other}. The shared tail must not only be equal, but also refer to the
    // same memory.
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

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn Size(self) -> usize { if !self.elements_.is_null() { (*self.elements_).size } else { 0 } }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn Size(self) -> usize { if !self.elements_.is_null() { (*self.elements_).size } else { 0 } }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn Size(self) -> usize { if !self.elements_.is_null() { (*self.elements_).size } else { 0 } }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn Size(self) -> usize { if !self.elements_.is_null() { (*self.elements_).size } else { 0 } }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn Size(self) -> usize { if !self.elements_.is_null() { (*self.elements_).size } else { 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_BranchCondition_iterator {
    pub current_: *mut FunctionalList_BranchCondition_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_FunctionalList_BranchCondition_iterator {
    pub current_: *mut FunctionalList_FunctionalList_BranchCondition_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_FunctionalList_NodeWithType_iterator {
    pub current_: *mut FunctionalList_FunctionalList_NodeWithType_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_Constraint_iterator {
    pub current_: *mut FunctionalList_Constraint_Cons,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionalList_NodeWithType_iterator {
    pub current_: *mut FunctionalList_NodeWithType_Cons,
}

impl FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn new(cur: *mut FunctionalList_BranchCondition_Cons) -> Self { Self { current_: cur } }
}

impl FunctionalList_FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn new(cur: *mut FunctionalList_FunctionalList_BranchCondition_Cons) -> Self { Self { current_: cur } }
}

impl FunctionalList_FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn new(cur: *mut FunctionalList_FunctionalList_NodeWithType_Cons) -> Self { Self { current_: cur } }
}

impl FunctionalList_Constraint_iterator {
    #[inline]
    pub unsafe fn new(cur: *mut FunctionalList_Constraint_Cons) -> Self { Self { current_: cur } }
}

impl FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn new(cur: *mut FunctionalList_NodeWithType_Cons) -> Self { Self { current_: cur } }
}

impl FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *const BranchCondition { &raw const (*self.current_).top }
}

impl FunctionalList_FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *const FunctionalList_BranchCondition { &raw const (*self.current_).top }
}

impl FunctionalList_FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *const FunctionalList_NodeWithType { &raw const (*self.current_).top }
}

impl FunctionalList_Constraint_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *const LoopVariableOptimizer_Constraint { &raw const (*self.current_).top }
}

impl FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *const NodeWithType { &raw const (*self.current_).top }
}

impl FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*(*this).current_).rest;
        this
    }
}

impl FunctionalList_FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*(*this).current_).rest;
        this
    }
}

impl FunctionalList_FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*(*this).current_).rest;
        this
    }
}

impl FunctionalList_Constraint_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*(*this).current_).rest;
        this
    }
}

impl FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*(*this).current_).rest;
        this
    }
}

impl FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }
}

impl FunctionalList_FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }
}

impl FunctionalList_FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }
}

impl FunctionalList_Constraint_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }
}

impl FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }
}

impl FunctionalList_BranchCondition_iterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_Constraint_iterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_NodeWithType_iterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn begin(self) -> FunctionalList_BranchCondition_iterator {
        FunctionalList_BranchCondition_iterator::new(self.elements_)
    }
}

impl FunctionalList_FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn begin(self) -> FunctionalList_FunctionalList_BranchCondition_iterator {
        FunctionalList_FunctionalList_BranchCondition_iterator::new(self.elements_)
    }
}

impl FunctionalList_FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn begin(self) -> FunctionalList_FunctionalList_NodeWithType_iterator {
        FunctionalList_FunctionalList_NodeWithType_iterator::new(self.elements_)
    }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn begin(self) -> FunctionalList_Constraint_iterator {
        FunctionalList_Constraint_iterator::new(self.elements_)
    }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn begin(self) -> FunctionalList_NodeWithType_iterator {
        FunctionalList_NodeWithType_iterator::new(self.elements_)
    }
}

impl FunctionalList_BranchCondition {
    #[inline]
    pub unsafe fn end(self) -> FunctionalList_BranchCondition_iterator {
        FunctionalList_BranchCondition_iterator::new(std::ptr::null_mut::<FunctionalList_BranchCondition_Cons>())
    }
}

impl FunctionalList_Constraint {
    #[inline]
    pub unsafe fn end(self) -> FunctionalList_Constraint_iterator {
        FunctionalList_Constraint_iterator::new(std::ptr::null_mut::<FunctionalList_Constraint_Cons>())
    }
}

impl FunctionalList_NodeWithType {
    #[inline]
    pub unsafe fn end(self) -> FunctionalList_NodeWithType_iterator {
        FunctionalList_NodeWithType_iterator::new(std::ptr::null_mut::<FunctionalList_NodeWithType_Cons>())
    }
}
