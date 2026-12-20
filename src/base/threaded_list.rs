// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/threaded-list.h

use crate::src::ast::ast::{Declaration, SloppyBlockFunctionStatement, VariableProxy, VariableProxy_UnresolvedNext};
use crate::src::ast::variables::Variable;
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState_Alternatives;
use crate::src::maglev::maglev_ir::{InlinedAllocation, Phi};
use crate::src::maglev::maglev_range_analysis::LessEqualConstraint;
use crate::src::parsing::parser::ParserFormalParameters_Parameter;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_Declaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_Parameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_SloppyBlockFunctionStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_Variable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_InlinedAllocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_LessEqualConstraint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_Alternatives {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_Phi {
    pub _empty: u8,
}

impl ThreadedListTraits_Declaration {
    #[inline]
    pub unsafe fn next(t: *mut Declaration) -> *mut *mut Declaration { Declaration::next(t) }
}

impl ThreadedListTraits_Parameter {
    #[inline]
    pub unsafe fn next(t: *mut ParserFormalParameters_Parameter) -> *mut *mut ParserFormalParameters_Parameter {
        ParserFormalParameters_Parameter::next(t)
    }
}

impl ThreadedListTraits_SloppyBlockFunctionStatement {
    #[inline]
    pub unsafe fn next(t: *mut SloppyBlockFunctionStatement) -> *mut *mut SloppyBlockFunctionStatement {
        SloppyBlockFunctionStatement::next(t)
    }
}

impl ThreadedListTraits_Variable {
    #[inline]
    pub unsafe fn next(t: *mut Variable) -> *mut *mut Variable { Variable::next(t) }
}

impl ThreadedListTraits_InlinedAllocation {
    #[inline]
    pub unsafe fn next(t: *mut InlinedAllocation) -> *mut *mut InlinedAllocation { InlinedAllocation::next(t) }
}

impl ThreadedListTraits_LessEqualConstraint {
    #[inline]
    pub unsafe fn next(t: *mut LessEqualConstraint) -> *mut *mut LessEqualConstraint { LessEqualConstraint::next(t) }
}

impl ThreadedListTraits_Alternatives {
    #[inline]
    pub unsafe fn next(
        t: *mut MergePointInterpreterFrameState_Alternatives,
    ) -> *mut *mut MergePointInterpreterFrameState_Alternatives {
        MergePointInterpreterFrameState_Alternatives::next(t)
    }
}

impl ThreadedListTraits_Phi {
    #[inline]
    pub unsafe fn next(t: *mut Phi) -> *mut *mut Phi { Phi::next(t) }
}

impl ThreadedListTraits_Declaration {
    #[inline]
    pub unsafe fn start(t: *mut *mut Declaration) -> *mut *mut Declaration { t }
}

impl ThreadedListTraits_Parameter {
    #[inline]
    pub unsafe fn base_start_Parameter_ptr_ptr_ef15d(
        t: *mut *mut ParserFormalParameters_Parameter,
    ) -> *mut *mut ParserFormalParameters_Parameter {
        t
    }
}

impl ThreadedListTraits_SloppyBlockFunctionStatement {
    #[inline]
    pub unsafe fn start(t: *mut *mut SloppyBlockFunctionStatement) -> *mut *mut SloppyBlockFunctionStatement { t }
}

impl ThreadedListTraits_Variable {
    #[inline]
    pub unsafe fn start(t: *mut *mut Variable) -> *mut *mut Variable { t }
}

impl ThreadedListTraits_InlinedAllocation {
    #[inline]
    pub unsafe fn start(t: *mut *mut InlinedAllocation) -> *mut *mut InlinedAllocation { t }
}

impl ThreadedListTraits_LessEqualConstraint {
    #[inline]
    pub unsafe fn start(t: *mut *mut LessEqualConstraint) -> *mut *mut LessEqualConstraint { t }
}

impl ThreadedListTraits_Alternatives {
    #[inline]
    pub unsafe fn start(
        t: *mut *mut MergePointInterpreterFrameState_Alternatives,
    ) -> *mut *mut MergePointInterpreterFrameState_Alternatives {
        t
    }
}

impl ThreadedListTraits_Phi {
    #[inline]
    pub unsafe fn start(t: *mut *mut Phi) -> *mut *mut Phi { t }
}

impl ThreadedListTraits_Parameter {
    #[inline]
    pub unsafe fn base_start_Parameter_ptr_ptr_e0a21(
        t: *const *mut ParserFormalParameters_Parameter,
    ) -> *const *mut ParserFormalParameters_Parameter {
        t
    }
}

// Represents a linked list that threads through the nodes in the linked list.
// Entries in the list are pointers to nodes. By default nodes need to have a
// T** next() method that returns the location where the next value is stored.
// The kSupportsUnsafeInsertion flag defines whether the list supports insertion
// of new elements into the list by just rewiring the next pointers without
// updating the list object itself. Such an insertion might invalidate the
// pointer to list tail and thus requires additional steps to recover the
// pointer to the tail.
// The default can be overwritten by providing a ThreadedTraits class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Declaration_EmptyBase {
    pub head_: *mut Declaration,
    pub tail_: *mut *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Parameter_EmptyBase {
    pub head_: *mut ParserFormalParameters_Parameter,
    pub tail_: *mut *mut ParserFormalParameters_Parameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_7bb2 {
    pub head_: *mut SloppyBlockFunctionStatement,
    pub tail_: *mut *mut SloppyBlockFunctionStatement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Variable_EmptyBase {
    pub head_: *mut Variable,
    pub tail_: *mut *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnresolvedList {
    pub head_: *mut VariableProxy,
    pub tail_: *mut *mut VariableProxy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_InlinedAllocation_EmptyBase {
    pub head_: *mut InlinedAllocation,
    pub tail_: *mut *mut InlinedAllocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_LessEqualConstraint_EmptyBase {
    pub head_: *mut LessEqualConstraint,
    pub tail_: *mut *mut LessEqualConstraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Alternatives_EmptyBase {
    pub head_: *mut MergePointInterpreterFrameState_Alternatives,
    pub tail_: *mut *mut MergePointInterpreterFrameState_Alternatives,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Phi_EmptyBase {
    pub head_: *mut Phi,
    pub tail_: *mut *mut Phi,
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<Declaration>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_Parameter_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<ParserFormalParameters_Parameter>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<SloppyBlockFunctionStatement>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<Variable>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<VariableProxy>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<InlinedAllocation>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<LessEqualConstraint>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_Alternatives_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<MergePointInterpreterFrameState_Alternatives>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<Phi>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut Declaration) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_Declaration::next(v);
    }
}

impl ThreadedListBase_Parameter_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut ParserFormalParameters_Parameter) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_Parameter::next(v);
    }
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut SloppyBlockFunctionStatement) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_SloppyBlockFunctionStatement::next(v);
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut Variable) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_Variable::next(v);
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut VariableProxy) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = VariableProxy_UnresolvedNext::next(v);
    }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut InlinedAllocation) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_InlinedAllocation::next(v);
    }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut LessEqualConstraint) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_LessEqualConstraint::next(v);
    }
}

impl ThreadedListBase_Alternatives_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut MergePointInterpreterFrameState_Alternatives) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_Alternatives::next(v);
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut Phi) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_Phi::next(v);
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn DropHead(this: *mut Self) {
        let old_head = (*this).head_;
        (*this).head_ = *VariableProxy_UnresolvedNext::next((*this).head_);
        if (*this).head_.is_null() {
            (*this).tail_ = &raw mut (*this).head_;
        }
        *VariableProxy_UnresolvedNext::next(old_head) = std::ptr::null_mut::<VariableProxy>();
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn DropHead(this: *mut Self) {
        let old_head = (*this).head_;
        (*this).head_ = *ThreadedListTraits_Phi::next((*this).head_);
        if (*this).head_.is_null() {
            (*this).tail_ = &raw mut (*this).head_;
        }
        *ThreadedListTraits_Phi::next(old_head) = std::ptr::null_mut::<Phi>();
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn Append(this: *mut Self, list: *mut Self) {
        if Self::is_empty(list) {
            return;
        }
        Self::EnsureValidTail(this);
        *(*this).tail_ = (*list).head_;
        (*this).tail_ = (*list).tail_;
        Self::Clear(list);
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn Append(this: *mut Self, list: *mut Self) {
        if Self::is_empty(list) {
            return;
        }
        Self::EnsureValidTail(this);
        *(*this).tail_ = (*list).head_;
        (*this).tail_ = (*list).tail_;
        Self::Clear(list);
    }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<Declaration>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<SloppyBlockFunctionStatement>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<Variable>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<VariableProxy>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<Phi>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).head_ = (*other).head_;
        (*this).tail_ = if !(*other).head_.is_null() { (*other).tail_ } else { &raw mut (*this).head_ };
        this
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, v: *mut VariableProxy) -> bool {
        let mut current = Self::first(this);
        if current == v {
            Self::DropHead(this);
            return true;
        }
        Self::EnsureValidTail(this);
        while !current.is_null() {
            let next = *VariableProxy_UnresolvedNext::next(current);
            if next == v {
                *VariableProxy_UnresolvedNext::next(current) = *VariableProxy_UnresolvedNext::next(next);
                *VariableProxy_UnresolvedNext::next(next) = std::ptr::null_mut::<VariableProxy>();
                if VariableProxy_UnresolvedNext::next(next) == (*this).tail_ {
                    (*this).tail_ = VariableProxy_UnresolvedNext::next(current);
                }
                return true;
            }
            current = next;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Declaration_EmptyBase_Iterator_ {
    pub entry_: *mut *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Parameter_EmptyBase_Iterator_ {
    pub entry_: *mut *mut ParserFormalParameters_Parameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_7bb2_Iterator_ {
    pub entry_: *mut *mut SloppyBlockFunctionStatement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Variable_EmptyBase_Iterator_ {
    pub entry_: *mut *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnresolvedList_Iterator_ {
    pub entry_: *mut *mut VariableProxy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
    pub entry_: *mut *mut InlinedAllocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
    pub entry_: *mut *mut LessEqualConstraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
    pub entry_: *mut *mut MergePointInterpreterFrameState_Alternatives,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Phi_EmptyBase_Iterator_ {
    pub entry_: *mut *mut Phi,
}

impl ThreadedListBase_Declaration_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_Declaration::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Parameter_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_Parameter::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_7bb2_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_SloppyBlockFunctionStatement::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Variable_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_Variable::next(*(*this).entry_);
        this
    }
}

impl UnresolvedList_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = VariableProxy_UnresolvedNext::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_InlinedAllocation::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_LessEqualConstraint::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_Alternatives::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Phi_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_Phi::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Declaration_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_Parameter_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_7bb2_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_Variable_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl UnresolvedList_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_Phi_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_Declaration_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Declaration { (*this).entry_ }
}

impl ThreadedListBase_Parameter_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut ParserFormalParameters_Parameter { (*this).entry_ }
}

impl ThreadedListBase_7bb2_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut SloppyBlockFunctionStatement { (*this).entry_ }
}

impl ThreadedListBase_Variable_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Variable { (*this).entry_ }
}

impl UnresolvedList_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut VariableProxy { (*this).entry_ }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut InlinedAllocation { (*this).entry_ }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut LessEqualConstraint { (*this).entry_ }
}

impl ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut MergePointInterpreterFrameState_Alternatives { (*this).entry_ }
}

impl ThreadedListBase_Phi_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut Phi { (*this).entry_ }
}

impl ThreadedListBase_Declaration_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Declaration { *(*this).entry_ }
}

impl ThreadedListBase_Phi_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Phi { *(*this).entry_ }
}

impl UnresolvedList_Iterator_ {
    #[inline]
    pub unsafe fn new() -> Self { Self { entry_: std::ptr::null_mut::<*mut VariableProxy>() } }
}

impl ThreadedListBase_Declaration_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut Declaration) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_Parameter_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut ParserFormalParameters_Parameter) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_7bb2_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut SloppyBlockFunctionStatement) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_Variable_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut Variable) -> Self { Self { entry_: entry } }
}

impl UnresolvedList_Iterator_ {
    #[inline]
    pub unsafe fn new_VariableProxy_ptr_ptr(entry: *mut *mut VariableProxy) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut InlinedAllocation) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut LessEqualConstraint) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut MergePointInterpreterFrameState_Alternatives) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_Phi_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut Phi) -> Self { Self { entry_: entry } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Parameter_EmptyBase_ConstIterator {
    pub entry_: *const *mut ParserFormalParameters_Parameter,
}

impl ThreadedListBase_Parameter_EmptyBase_ConstIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_Parameter::next(*(*this).entry_);
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }

    #[inline]
    pub unsafe fn op_deref(self) -> *const ParserFormalParameters_Parameter { *self.entry_ }

    #[inline]
    pub unsafe fn new(entry: *const *mut ParserFormalParameters_Parameter) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_Declaration_EmptyBase_Iterator_ {
        ThreadedListBase_Declaration_EmptyBase_Iterator_::new(ThreadedListTraits_Declaration::start(
            &raw mut (*this).head_,
        ))
    }
}

impl ThreadedListBase_Parameter_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_Parameter_EmptyBase_Iterator_ {
        ThreadedListBase_Parameter_EmptyBase_Iterator_::new(
            ThreadedListTraits_Parameter::base_start_Parameter_ptr_ptr_ef15d(&raw mut (*this).head_),
        )
    }
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_7bb2_Iterator_ {
        ThreadedListBase_7bb2_Iterator_::new(ThreadedListTraits_SloppyBlockFunctionStatement::start(
            &raw mut (*this).head_,
        ))
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_Variable_EmptyBase_Iterator_ {
        ThreadedListBase_Variable_EmptyBase_Iterator_::new(ThreadedListTraits_Variable::start(&raw mut (*this).head_))
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> UnresolvedList_Iterator_ {
        UnresolvedList_Iterator_::new_VariableProxy_ptr_ptr(VariableProxy_UnresolvedNext::start(&raw mut (*this).head_))
    }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
        ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_::new(ThreadedListTraits_InlinedAllocation::start(
            &raw mut (*this).head_,
        ))
    }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
        ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_::new(ThreadedListTraits_LessEqualConstraint::start(
            &raw mut (*this).head_,
        ))
    }
}

impl ThreadedListBase_Alternatives_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
        ThreadedListBase_Alternatives_EmptyBase_Iterator_::new(ThreadedListTraits_Alternatives::start(
            &raw mut (*this).head_,
        ))
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_Phi_EmptyBase_Iterator_ {
        ThreadedListBase_Phi_EmptyBase_Iterator_::new(ThreadedListTraits_Phi::start(&raw mut (*this).head_))
    }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_Declaration_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_Declaration_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_Parameter_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_Parameter_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_Parameter_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_7bb2_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_7bb2_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_Variable_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_Variable_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> UnresolvedList_Iterator_ {
        Self::EnsureValidTail(this);
        UnresolvedList_Iterator_::new_VariableProxy_ptr_ptr((*this).tail_)
    }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_Alternatives_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_Alternatives_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_Phi_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_Phi_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_Parameter_EmptyBase {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> ThreadedListBase_Parameter_EmptyBase_ConstIterator {
        ThreadedListBase_Parameter_EmptyBase_ConstIterator::new(
            ThreadedListTraits_Parameter::base_start_Parameter_ptr_ptr_e0a21(&raw const (*this).head_),
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> ThreadedListBase_Parameter_EmptyBase_ConstIterator {
        Self::EnsureValidTail(this);
        ThreadedListBase_Parameter_EmptyBase_ConstIterator::new((*(this as *mut Self)).tail_)
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    // Rewinds the list's tail to the reset point, i.e., cutting of the rest of
    // the list, including the reset_point.
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, reset_point: ThreadedListBase_Variable_EmptyBase_Iterator_) {
        (*this).tail_ = reset_point.entry_;
        *(*this).tail_ = std::ptr::null_mut::<Variable>();
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, reset_point: UnresolvedList_Iterator_) {
        (*this).tail_ = reset_point.entry_;
        *(*this).tail_ = std::ptr::null_mut::<VariableProxy>();
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    // Moves the tail of the from_list, starting at the from_location, to the end
    // of this list.
    #[inline]
    pub unsafe fn MoveTail(
        this: *mut Self,
        from_list: *mut Self,
        mut from_location: ThreadedListBase_Variable_EmptyBase_Iterator_,
    ) {
        if !Self::end(from_list).op_eq(from_location) {
            *(*this).tail_ = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut from_location);
            (*this).tail_ = (*from_list).tail_;
            Self::Rewind(from_list, from_location);
        }
    }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn MoveTail(this: *mut Self, from_list: *mut Self, mut from_location: UnresolvedList_Iterator_) {
        if !Self::end(from_list).op_eq(from_location) {
            *(*this).tail_ = *UnresolvedList_Iterator_::op_deref(&raw mut from_location);
            (*this).tail_ = (*from_list).tail_;
            Self::Rewind(from_list, from_location);
        }
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    // Removes the element at `it`, and returns a new iterator pointing to the
    // element following the removed element (if `it` was pointing to the last
    // element, then `end()` is returned). The head and the tail are updated. `it`
    // should not be `end()`. Iterators that are currently on the same element as
    // `it` are invalidated. Other iterators are not affected. If the last element
    // is removed, existing `end()` iterators will be invalidated.
    #[inline]
    pub unsafe fn RemoveAt(
        this: *mut Self,
        it: ThreadedListBase_Phi_EmptyBase_Iterator_,
    ) -> ThreadedListBase_Phi_EmptyBase_Iterator_ {
        if *it.entry_ == (*this).head_ {
            Self::DropHead(this);
            Self::begin(this)
        } else if (*this).tail_ == ThreadedListTraits_Phi::next(*it.entry_) {
            (*this).tail_ = it.entry_;
            *it.entry_ = std::ptr::null_mut::<Phi>();
            Self::end(this)
        } else {
            let old_entry = *it.entry_;
            *it.entry_ = *ThreadedListTraits_Phi::next(*it.entry_);
            *ThreadedListTraits_Phi::next(old_entry) = std::ptr::null_mut::<Phi>();
            ThreadedListBase_Phi_EmptyBase_Iterator_::new(it.entry_)
        }
    }
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head_.is_null() }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head_.is_null() }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head_.is_null() }
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut VariableProxy { (*this).head_ }
}

impl ThreadedListBase_Alternatives_EmptyBase {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut MergePointInterpreterFrameState_Alternatives { (*this).head_ }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut Phi { (*this).head_ }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_Parameter_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_Variable_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl UnresolvedList {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_InlinedAllocation_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_Alternatives_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}
