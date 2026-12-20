// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/threaded-list.h

use crate::src::ast::ast::Declaration;
use crate::src::ast::variables::Variable;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{
    ThreadedListBase_Declaration_EmptyBase, ThreadedListBase_Declaration_EmptyBase_Iterator_,
    ThreadedListBase_Variable_EmptyBase_Iterator_,
};
use crate::test_::unittests::base::threaded_list_unittest::{ThreadedListTestNode, ThreadedListTestNode_OtherTraits};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_f549, CmpEQImpl_fc3f};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTraits_ThreadedListTestNode {
    pub _empty: u8,
}

impl ThreadedListTraits_ThreadedListTestNode {
    #[inline]
    pub unsafe fn next(t: *mut ThreadedListTestNode) -> *mut *mut ThreadedListTestNode { ThreadedListTestNode::next(t) }

    #[inline]
    pub unsafe fn start(t: *mut *mut ThreadedListTestNode) -> *mut *mut ThreadedListTestNode { t }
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
pub struct ThreadedListBase_fd94 {
    pub head_: *mut ThreadedListTestNode,
    pub tail_: *mut *mut ThreadedListTestNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_ThreadedListTestNode_EmptyBase {
    pub head_: *mut ThreadedListTestNode,
    pub tail_: *mut *mut ThreadedListTestNode,
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<ThreadedListTestNode>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<ThreadedListTestNode>();
        (*this).tail_ = &raw mut (*this).head_;
    }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut ThreadedListTestNode) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTestNode_OtherTraits::next(v);
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn Add(this: *mut Self, v: *mut ThreadedListTestNode) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits_ThreadedListTestNode::next(v);
    }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn AddFront(this: *mut Self, v: *mut ThreadedListTestNode) {
        let next = ThreadedListTestNode_OtherTraits::next(v);
        *next = (*this).head_;
        if (*this).head_.is_null() {
            (*this).tail_ = next;
        }
        (*this).head_ = v;
    }

    #[inline]
    pub unsafe fn DropHead(this: *mut Self) {
        let old_head = (*this).head_;
        (*this).head_ = *ThreadedListTestNode_OtherTraits::next((*this).head_);
        if (*this).head_.is_null() {
            (*this).tail_ = &raw mut (*this).head_;
        }
        *ThreadedListTestNode_OtherTraits::next(old_head) = std::ptr::null_mut::<ThreadedListTestNode>();
    }

    #[inline]
    pub unsafe fn Contains(this: *mut Self, v: *mut ThreadedListTestNode) -> bool {
        let mut it = Self::begin(this);
        while !{
            let a_1 = Self::end(this);
            it.op_eq(a_1)
        } {
            if *ThreadedListBase_fd94_Iterator_::op_deref(&raw mut it) == v {
                return true;
            }
            ThreadedListBase_fd94_Iterator_::op_inc(&raw mut it);
        }
        false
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
    pub unsafe fn Prepend(this: *mut Self, list: *mut Self) {
        if (*list).head_.is_null() {
            return;
        }
        Self::EnsureValidTail(this);
        let new_head = (*list).head_;
        *(*list).tail_ = (*this).head_;
        if (*this).head_.is_null() {
            (*this).tail_ = (*list).tail_;
        }
        (*this).head_ = new_head;
        Self::Clear(list);
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).head_ = std::ptr::null_mut::<ThreadedListTestNode>();
        (*this).tail_ = &raw mut (*this).head_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).head_ = (*other).head_;
        (*this).tail_ = if !(*other).head_.is_null() { (*other).tail_ } else { &raw mut (*this).head_ };
        this
    }

    #[inline]
    pub unsafe fn ctor_ThreadedListBase_fd94_ref(this: *mut Self, other: *mut Self) {
        (*this).head_ = (*other).head_;
        (*this).tail_ = if !(*other).head_.is_null() { (*other).tail_ } else { &raw mut (*this).head_ };
    }

    #[inline]
    pub unsafe fn Remove(this: *mut Self, v: *mut ThreadedListTestNode) -> bool {
        let mut current = Self::first(this);
        if current == v {
            Self::DropHead(this);
            return true;
        }
        Self::EnsureValidTail(this);
        while !current.is_null() {
            let next = *ThreadedListTestNode_OtherTraits::next(current);
            if next == v {
                *ThreadedListTestNode_OtherTraits::next(current) = *ThreadedListTestNode_OtherTraits::next(next);
                *ThreadedListTestNode_OtherTraits::next(next) = std::ptr::null_mut::<ThreadedListTestNode>();
                if ThreadedListTestNode_OtherTraits::next(next) == (*this).tail_ {
                    (*this).tail_ = ThreadedListTestNode_OtherTraits::next(current);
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
pub struct ThreadedListBase_fd94_Iterator_ {
    pub entry_: *mut *mut ThreadedListTestNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
    pub entry_: *mut *mut ThreadedListTestNode,
}

impl ThreadedListBase_fd94_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTestNode_OtherTraits::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits_ThreadedListTestNode::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_fd94_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }
}

impl ThreadedListBase_fd94_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut ThreadedListTestNode { (*this).entry_ }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut *mut ThreadedListTestNode { (*this).entry_ }
}

impl ThreadedListBase_Variable_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Variable { *(*this).entry_ }
}

impl ThreadedListBase_fd94_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut ThreadedListTestNode) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn new(entry: *mut *mut ThreadedListTestNode) -> Self { Self { entry_: entry } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListBase_fd94_ConstIterator {
    pub entry_: *const *mut ThreadedListTestNode,
}

impl ThreadedListBase_fd94_ConstIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTestNode_OtherTraits::next(*(*this).entry_);
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.entry_ == other.entry_ }

    #[inline]
    pub unsafe fn new(entry: *const *mut ThreadedListTestNode) -> Self { Self { entry_: entry } }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_fd94_Iterator_ {
        ThreadedListBase_fd94_Iterator_::new(
            ThreadedListTestNode_OtherTraits::base_start_ThreadedListTestNode_ptr_ptr_d95c0(&raw mut (*this).head_),
        )
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
        ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::new(ThreadedListTraits_ThreadedListTestNode::start(
            &raw mut (*this).head_,
        ))
    }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_fd94_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_fd94_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
        Self::EnsureValidTail(this);
        ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::new((*this).tail_)
    }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> ThreadedListBase_fd94_ConstIterator {
        ThreadedListBase_fd94_ConstIterator::new(
            ThreadedListTestNode_OtherTraits::base_start_ThreadedListTestNode_ptr_ptr_fdbac(&raw const (*this).head_),
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> ThreadedListBase_fd94_ConstIterator {
        Self::EnsureValidTail(this);
        ThreadedListBase_fd94_ConstIterator::new((*(this as *mut Self)).tail_)
    }

    // Rewinds the list's tail to the reset point, i.e., cutting of the rest of
    // the list, including the reset_point.
    #[inline]
    pub unsafe fn Rewind(this: *mut Self, reset_point: ThreadedListBase_fd94_Iterator_) {
        (*this).tail_ = reset_point.entry_;
        *(*this).tail_ = std::ptr::null_mut::<ThreadedListTestNode>();
    }

    // Removes the element at `it`, and returns a new iterator pointing to the
    // element following the removed element (if `it` was pointing to the last
    // element, then `end()` is returned). The head and the tail are updated. `it`
    // should not be `end()`. Iterators that are currently on the same element as
    // `it` are invalidated. Other iterators are not affected. If the last element
    // is removed, existing `end()` iterators will be invalidated.
    #[inline]
    pub unsafe fn RemoveAt(this: *mut Self, it: ThreadedListBase_fd94_Iterator_) -> ThreadedListBase_fd94_Iterator_ {
        if *it.entry_ == (*this).head_ {
            Self::DropHead(this);
            Self::begin(this)
        } else if (*this).tail_ == ThreadedListTestNode_OtherTraits::next(*it.entry_) {
            (*this).tail_ = it.entry_;
            *it.entry_ = std::ptr::null_mut::<ThreadedListTestNode>();
            Self::end(this)
        } else {
            let old_entry = *it.entry_;
            *it.entry_ = *ThreadedListTestNode_OtherTraits::next(*it.entry_);
            *ThreadedListTestNode_OtherTraits::next(old_entry) = std::ptr::null_mut::<ThreadedListTestNode>();
            ThreadedListBase_fd94_Iterator_::new(it.entry_)
        }
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head_.is_null() }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { (*this).head_.is_null() }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut ThreadedListTestNode { (*this).head_ }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut ThreadedListTestNode { (*this).head_ }
}

impl ThreadedListBase_fd94 {
    // Slow. For testing purposes.
    #[inline]
    pub unsafe fn LengthForTest(this: *mut Self) -> i32 {
        let mut result: i32 = 0;
        let mut t = Self::begin(this);
        while !{
            let a_1 = Self::end(this);
            t.op_eq(a_1)
        } {
            result = result.wrapping_add(1);
            ThreadedListBase_fd94_Iterator_::op_inc(&raw mut t);
        }
        result
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn LengthForTest(this: *mut Self) -> i32 {
        let mut result: i32 = 0;
        let mut t = Self::begin(this);
        while !{
            let a_1 = Self::end(this);
            t.op_eq(a_1)
        } {
            result = result.wrapping_add(1);
            ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::op_inc(&raw mut t);
        }
        result
    }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn LengthForTest(this: *mut Self) -> i32 {
        let mut result: i32 = 0;
        let mut t = Self::begin(this);
        while !{
            let a_1 = Self::end(this);
            t.op_eq(a_1)
        } {
            result = result.wrapping_add(1);
            ThreadedListBase_Declaration_EmptyBase_Iterator_::op_inc(&raw mut t);
        }
        result
    }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn AtForTest(this: *mut Self, mut i: i32) -> *mut ThreadedListTestNode {
        let mut t = Self::begin(this);
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            ThreadedListBase_fd94_Iterator_::op_inc(&raw mut t);
        }
        *ThreadedListBase_fd94_Iterator_::op_deref(&raw mut t)
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn AtForTest(this: *mut Self, mut i: i32) -> *mut ThreadedListTestNode {
        let mut t = Self::begin(this);
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::op_inc(&raw mut t);
        }
        *ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::op_deref(&raw mut t)
    }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn AtForTest(this: *mut Self, mut i: i32) -> *mut Declaration {
        let mut t = Self::begin(this);
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            ThreadedListBase_Declaration_EmptyBase_Iterator_::op_inc(&raw mut t);
        }
        *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut t)
    }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn Verify(this: *const Self) -> bool {
        let mut last = Self::first(this);
        if last.is_null() {
            let _cmp = CmpEQImpl_f549(&raw const (*this).head_, (*(this as *mut Self)).tail_);
            rt::check!(_cmp, V8_Fatal, c"&head_ == tail_");
        } else {
            while !(*ThreadedListTestNode_OtherTraits::next(last)).is_null() {
                last = *ThreadedListTestNode_OtherTraits::next(last);
            }
            let _cmp = CmpEQImpl_fc3f(ThreadedListTestNode_OtherTraits::next(last), (*(this as *mut Self)).tail_);
            rt::check!(_cmp, V8_Fatal, c"TLTraits::next(last) == tail_");
        }
        true
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn Verify(this: *const Self) -> bool {
        let mut last = Self::first(this);
        if last.is_null() {
            let _cmp = CmpEQImpl_f549(&raw const (*this).head_, (*(this as *mut Self)).tail_);
            rt::check!(_cmp, V8_Fatal, c"&head_ == tail_");
        } else {
            while !(*ThreadedListTraits_ThreadedListTestNode::next(last)).is_null() {
                last = *ThreadedListTraits_ThreadedListTestNode::next(last);
            }
            let _cmp =
                CmpEQImpl_fc3f(ThreadedListTraits_ThreadedListTestNode::next(last), (*(this as *mut Self)).tail_);
            rt::check!(_cmp, V8_Fatal, c"TLTraits::next(last) == tail_");
        }
        true
    }
}

impl ThreadedListBase_fd94 {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn EnsureValidTail(this: *const Self) {}
}
