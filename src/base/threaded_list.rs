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
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::threaded_list_unittest::ThreadedListTestNode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ThreadedListTraits<Declaration> {
    #[inline]
    pub unsafe fn next_Declaration_ptr(t: *mut Declaration) -> *mut *mut Declaration { Declaration::next(t) }
}

impl ThreadedListTraits<ParserFormalParameters_Parameter> {
    #[inline]
    pub unsafe fn next_Parameter_ptr(
        t: *mut ParserFormalParameters_Parameter,
    ) -> *mut *mut ParserFormalParameters_Parameter {
        ParserFormalParameters_Parameter::next(t)
    }
}

impl ThreadedListTraits<SloppyBlockFunctionStatement> {
    #[inline]
    pub unsafe fn next_SloppyBlockFunctionStatement_ptr(
        t: *mut SloppyBlockFunctionStatement,
    ) -> *mut *mut SloppyBlockFunctionStatement {
        SloppyBlockFunctionStatement::next(t)
    }
}

impl ThreadedListTraits<Variable> {
    #[inline]
    pub unsafe fn next_Variable_ptr(t: *mut Variable) -> *mut *mut Variable { Variable::next(t) }
}

impl ThreadedListTraits<InlinedAllocation> {
    #[inline]
    pub unsafe fn next_InlinedAllocation_ptr(t: *mut InlinedAllocation) -> *mut *mut InlinedAllocation {
        InlinedAllocation::next(t)
    }
}

impl ThreadedListTraits<LessEqualConstraint> {
    #[inline]
    pub unsafe fn next_LessEqualConstraint_ptr(t: *mut LessEqualConstraint) -> *mut *mut LessEqualConstraint {
        LessEqualConstraint::next(t)
    }
}

impl ThreadedListTraits<MergePointInterpreterFrameState_Alternatives> {
    #[inline]
    pub unsafe fn next_Alternatives_ptr(
        t: *mut MergePointInterpreterFrameState_Alternatives,
    ) -> *mut *mut MergePointInterpreterFrameState_Alternatives {
        MergePointInterpreterFrameState_Alternatives::next(t)
    }
}

impl ThreadedListTraits<Phi> {
    #[inline]
    pub unsafe fn next(t: *mut Phi) -> *mut *mut Phi { Phi::next(t) }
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
pub struct ThreadedListBase<T, TLTraits> {
    pub head_: *mut T,
    /// We need to ensure a valid `tail_` even when using a
    /// const Iterator.
    pub tail_: *mut *mut T,
    pub _of: std::marker::PhantomData<TLTraits>,
}

#[cfg(feature = "unittests")]
pub type ThreadedListBase_ThreadedListTestNode_EmptyBase =
    ThreadedListBase<ThreadedListTestNode, ThreadedListTraits<ThreadedListTestNode>>;

pub type ThreadedListBase_Declaration_EmptyBase = ThreadedListBase<Declaration, ThreadedListTraits<Declaration>>;

pub type ThreadedListBase_Parameter_EmptyBase =
    ThreadedListBase<ParserFormalParameters_Parameter, ThreadedListTraits<ParserFormalParameters_Parameter>>;

pub type ThreadedListBase_7bb2 =
    ThreadedListBase<SloppyBlockFunctionStatement, ThreadedListTraits<SloppyBlockFunctionStatement>>;

pub type ThreadedListBase_Variable_EmptyBase = ThreadedListBase<Variable, ThreadedListTraits<Variable>>;

pub type ThreadedListBase_InlinedAllocation_EmptyBase =
    ThreadedListBase<InlinedAllocation, ThreadedListTraits<InlinedAllocation>>;

pub type ThreadedListBase_LessEqualConstraint_EmptyBase =
    ThreadedListBase<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>;

pub type ThreadedListBase_Alternatives_EmptyBase = ThreadedListBase<
    MergePointInterpreterFrameState_Alternatives,
    ThreadedListTraits<MergePointInterpreterFrameState_Alternatives>,
>;

pub type ThreadedListBase_Phi_EmptyBase = ThreadedListBase<Phi, ThreadedListTraits<Phi>>;

impl<T: Copy, TLTraits: Copy> ThreadedListBase<T, TLTraits> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<T>();
        (*this).tail_ = &raw mut (*this).head_;
    }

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

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<T>();
        (*this).tail_ = &raw mut (*this).head_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).head_ = (*other).head_;
        (*this).tail_ = if !(*other).head_.is_null() { (*other).tail_ } else { &raw mut (*this).head_ };
        this
    }

    #[inline]
    pub unsafe fn base_begin_1acd5(this: *mut Self) -> ThreadedListBase_Iterator_<T, TLTraits> {
        ThreadedListBase_Iterator_::<T, TLTraits>::new_T(&raw mut (*this).head_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_Iterator_<T, TLTraits> {
        Self::EnsureValidTail(this);
        ThreadedListBase_Iterator_::<T, TLTraits>::new_T((*this).tail_)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> ThreadedListBase_ConstIterator<T, TLTraits> {
        ThreadedListBase_ConstIterator::<T, TLTraits>::new(&raw const (*this).head_)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> ThreadedListBase_ConstIterator<T, TLTraits> {
        Self::EnsureValidTail(this);
        ThreadedListBase_ConstIterator::<T, TLTraits>::new((*(this as *mut Self)).tail_)
    }

    /// Rewinds the list's tail to the reset point, i.e., cutting of the rest of
    /// the list, including the reset_point.
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, reset_point: ThreadedListBase_Iterator_<T, TLTraits>) {
        (*this).tail_ = reset_point.entry_;
        *(*this).tail_ = std::ptr::null_mut::<T>();
    }

    /// Moves the tail of the from_list, starting at the from_location, to the end
    /// of this list.
    #[inline]
    pub unsafe fn MoveTail(
        this: *mut Self,
        from_list: *mut Self,
        mut from_location: ThreadedListBase_Iterator_<T, TLTraits>,
    ) {
        if !Self::end(from_list).op_eq(from_location) {
            *(*this).tail_ = *ThreadedListBase_Iterator_::<T, TLTraits>::op_deref(&raw mut from_location);
            (*this).tail_ = (*from_list).tail_;
            Self::Rewind(from_list, from_location);
        }
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head_.is_null() }

    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut T { (*this).head_ }

    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn Add_Declaration_ptr(this: *mut Self, v: *mut Declaration) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<Declaration>::next_Declaration_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }
}

impl ThreadedListBase_Parameter_EmptyBase {
    #[inline]
    pub unsafe fn Add_Parameter_ptr(this: *mut Self, v: *mut ParserFormalParameters_Parameter) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<ParserFormalParameters_Parameter>::next_Parameter_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }
}

impl ThreadedListBase_7bb2 {
    #[inline]
    pub unsafe fn Add_SloppyBlockFunctionStatement_ptr(this: *mut Self, v: *mut SloppyBlockFunctionStatement) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<SloppyBlockFunctionStatement>::next_SloppyBlockFunctionStatement_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }
}

impl ThreadedListBase_Variable_EmptyBase {
    #[inline]
    pub unsafe fn Add_Variable_ptr(this: *mut Self, v: *mut Variable) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<Variable>::next_Variable_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }
}

impl ThreadedListBase<VariableProxy, VariableProxy_UnresolvedNext> {
    #[inline]
    pub unsafe fn Add_VariableProxy_ptr(this: *mut Self, v: *mut VariableProxy) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = VariableProxy_UnresolvedNext::next(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }

    #[inline]
    pub unsafe fn base_DropHead_a6cbe(this: *mut Self) {
        let old_head = (*this).head_;
        (*this).head_ = *VariableProxy_UnresolvedNext::next((*this).head_);
        if (*this).head_.is_null() {
            (*this).tail_ = &raw mut (*this).head_;
        }
        *VariableProxy_UnresolvedNext::next(old_head) = std::ptr::null_mut::<VariableProxy>();
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, v: *mut VariableProxy) -> bool {
        let mut current = Self::first(this);
        if current == v {
            Self::base_DropHead_a6cbe(this);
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

    #[inline]
    pub unsafe fn base_begin_b5bb6(
        this: *mut Self,
    ) -> ThreadedListBase_Iterator_<VariableProxy, VariableProxy_UnresolvedNext> {
        ThreadedListBase_Iterator_::<VariableProxy, VariableProxy_UnresolvedNext>::new_T(
            VariableProxy_UnresolvedNext::start(&raw mut (*this).head_),
        )
    }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase {
    #[inline]
    pub unsafe fn Add_InlinedAllocation_ptr(this: *mut Self, v: *mut InlinedAllocation) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<InlinedAllocation>::next_InlinedAllocation_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase {
    #[inline]
    pub unsafe fn Add_LessEqualConstraint_ptr(this: *mut Self, v: *mut LessEqualConstraint) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<LessEqualConstraint>::next_LessEqualConstraint_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }
}

impl ThreadedListBase_Alternatives_EmptyBase {
    #[inline]
    pub unsafe fn Add_Alternatives_ptr(this: *mut Self, v: *mut MergePointInterpreterFrameState_Alternatives) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<MergePointInterpreterFrameState_Alternatives>::next_Alternatives_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }
}

impl ThreadedListBase_Phi_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut Phi) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<Phi>::next(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }

    #[inline]
    pub unsafe fn base_DropHead_80346(this: *mut Self) {
        let old_head = (*this).head_;
        (*this).head_ = *ThreadedListTraits::<Phi>::next((*this).head_);
        if (*this).head_.is_null() {
            (*this).tail_ = &raw mut (*this).head_;
        }
        *ThreadedListTraits::<Phi>::next(old_head) = std::ptr::null_mut::<Phi>();
    }

    /// Removes the element at `it`, and returns a new iterator pointing to the
    /// element following the removed element (if `it` was pointing to the last
    /// element, then `end()` is returned). The head and the tail are updated. `it`
    /// should not be `end()`. Iterators that are currently on the same element as
    /// `it` are invalidated. Other iterators are not affected. If the last element
    /// is removed, existing `end()` iterators will be invalidated.
    #[inline]
    pub unsafe fn base_RemoveAt_Iterator__4ecb6(
        this: *mut Self,
        it: ThreadedListBase_Phi_EmptyBase_Iterator_,
    ) -> ThreadedListBase_Phi_EmptyBase_Iterator_ {
        if *it.entry_ == (*this).head_ {
            Self::base_DropHead_80346(this);
            Self::base_begin_1acd5(this)
        } else if (*this).tail_ == ThreadedListTraits::<Phi>::next(*it.entry_) {
            (*this).tail_ = it.entry_;
            *it.entry_ = std::ptr::null_mut::<Phi>();
            Self::end(this)
        } else {
            let old_entry = *it.entry_;
            *it.entry_ = *ThreadedListTraits::<Phi>::next(*it.entry_);
            *ThreadedListTraits::<Phi>::next(old_entry) = std::ptr::null_mut::<Phi>();
            ThreadedListBase_Phi_EmptyBase_Iterator_::new_T(it.entry_)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_Iterator_<T, TLTraits> {
    pub entry_: *mut *mut T,
    pub _of: std::marker::PhantomData<TLTraits>,
}

#[cfg(feature = "unittests")]
pub type ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ =
    ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTraits<ThreadedListTestNode>>;

pub type ThreadedListBase_Declaration_EmptyBase_Iterator_ =
    ThreadedListBase_Iterator_<Declaration, ThreadedListTraits<Declaration>>;

pub type ThreadedListBase_Parameter_EmptyBase_Iterator_ =
    ThreadedListBase_Iterator_<ParserFormalParameters_Parameter, ThreadedListTraits<ParserFormalParameters_Parameter>>;

pub type ThreadedListBase_7bb2_Iterator_ =
    ThreadedListBase_Iterator_<SloppyBlockFunctionStatement, ThreadedListTraits<SloppyBlockFunctionStatement>>;

pub type ThreadedListBase_Variable_EmptyBase_Iterator_ =
    ThreadedListBase_Iterator_<Variable, ThreadedListTraits<Variable>>;

pub type ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ =
    ThreadedListBase_Iterator_<InlinedAllocation, ThreadedListTraits<InlinedAllocation>>;

pub type ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ =
    ThreadedListBase_Iterator_<LessEqualConstraint, ThreadedListTraits<LessEqualConstraint>>;

pub type ThreadedListBase_Alternatives_EmptyBase_Iterator_ = ThreadedListBase_Iterator_<
    MergePointInterpreterFrameState_Alternatives,
    ThreadedListTraits<MergePointInterpreterFrameState_Alternatives>,
>;

pub type ThreadedListBase_Phi_EmptyBase_Iterator_ = ThreadedListBase_Iterator_<Phi, ThreadedListTraits<Phi>>;

impl ThreadedListBase_Declaration_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_7d594(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<Declaration>::next_Declaration_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Parameter_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_bd89a(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<ParserFormalParameters_Parameter>::next_Parameter_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_7bb2_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_7ca80(this: *mut Self) -> *mut Self {
        (*this).entry_ =
            ThreadedListTraits::<SloppyBlockFunctionStatement>::next_SloppyBlockFunctionStatement_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Variable_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_b3c1c(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<Variable>::next_Variable_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Iterator_<VariableProxy, VariableProxy_UnresolvedNext> {
    #[inline]
    pub unsafe fn base_op_inc_9b730(this: *mut Self) -> *mut Self {
        (*this).entry_ = VariableProxy_UnresolvedNext::next(*(*this).entry_);
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { entry_: std::ptr::null_mut::<*mut VariableProxy>(), _of: std::marker::PhantomData }
    }
}

impl ThreadedListBase_InlinedAllocation_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_17788(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<InlinedAllocation>::next_InlinedAllocation_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_LessEqualConstraint_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_86725(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<LessEqualConstraint>::next_LessEqualConstraint_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Alternatives_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_b0751(this: *mut Self) -> *mut Self {
        (*this).entry_ =
            ThreadedListTraits::<MergePointInterpreterFrameState_Alternatives>::next_Alternatives_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Phi_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_d23b0(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<Phi>::next(*(*this).entry_);
        this
    }
}

impl<T: Copy, TLTraits: Copy> ThreadedListBase_Iterator_<T, TLTraits> {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut T { (*this).entry_ }

    #[inline]
    pub unsafe fn new_T(entry: *mut *mut T) -> Self { Self { entry_: entry, _of: std::marker::PhantomData } }
}

impl<T: Copy> ThreadedListBase_Iterator_<T, ThreadedListTraits<T>> {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut T { *(*this).entry_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_ConstIterator<T, TLTraits> {
    pub entry_: *const *mut T,
    pub _of: std::marker::PhantomData<TLTraits>,
}

pub type ThreadedListBase_Parameter_EmptyBase_ConstIterator = ThreadedListBase_ConstIterator<
    ParserFormalParameters_Parameter,
    ThreadedListTraits<ParserFormalParameters_Parameter>,
>;

impl ThreadedListBase_Parameter_EmptyBase_ConstIterator {
    #[inline]
    pub unsafe fn base_op_inc_b028b(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<ParserFormalParameters_Parameter>::next_Parameter_ptr(*(*this).entry_);
        this
    }

    #[inline]
    pub unsafe fn op_deref(self) -> *const ParserFormalParameters_Parameter { *self.entry_ }
}

impl<T: Copy, TLTraits: Copy> ThreadedListBase_ConstIterator<T, TLTraits> {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }

    #[inline]
    pub unsafe fn new(entry: *const *mut T) -> Self { Self { entry_: entry, _of: std::marker::PhantomData } }
}
