// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/threaded-list.h

use crate::src::ast::ast::Declaration;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_a67a9, base_CmpEQImpl_T_T_424_b3773};
use crate::src::base::threaded_list::{
    ThreadedListBase, ThreadedListBase_ConstIterator, ThreadedListBase_Declaration_EmptyBase,
    ThreadedListBase_Declaration_EmptyBase_Iterator_, ThreadedListBase_Iterator_,
    ThreadedListBase_ThreadedListTestNode_EmptyBase, ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_,
    ThreadedListTraits,
};
use crate::test_::unittests::base::threaded_list_unittest::{ThreadedListTestNode, ThreadedListTestNode_OtherTraits};

impl ThreadedListTraits<ThreadedListTestNode> {
    #[inline]
    pub unsafe fn next_ThreadedListTestNode_ptr(t: *mut ThreadedListTestNode) -> *mut *mut ThreadedListTestNode {
        ThreadedListTestNode::next(t)
    }
}

impl ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits> {
    #[inline]
    pub unsafe fn base_Add_ThreadedListTestNode_ptr_de0af(this: *mut Self, v: *mut ThreadedListTestNode) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTestNode_OtherTraits::next(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }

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
    pub unsafe fn base_DropHead_f4871(this: *mut Self) {
        let old_head = (*this).head_;
        (*this).head_ = *ThreadedListTestNode_OtherTraits::next((*this).head_);
        if (*this).head_.is_null() {
            (*this).tail_ = &raw mut (*this).head_;
        }
        *ThreadedListTestNode_OtherTraits::next(old_head) = std::ptr::null_mut::<ThreadedListTestNode>();
    }

    #[inline]
    pub unsafe fn Contains(this: *mut Self, v: *mut ThreadedListTestNode) -> bool {
        let mut it = Self::base_begin_1acd5(this);
        while !{
            let a_1 = Self::end(this);
            it.op_eq(a_1)
        } {
            if *ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
                &raw mut it,
            ) == v
            {
                return true;
            }
            ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(
                &raw mut it,
            );
        }
        false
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
    pub unsafe fn ctor_ThreadedListBase_fd94_ref(this: *mut Self, other: *mut Self) {
        (*this).head_ = (*other).head_;
        (*this).tail_ = if !(*other).head_.is_null() { (*other).tail_ } else { &raw mut (*this).head_ };
    }

    #[inline]
    pub unsafe fn Remove_ThreadedListTestNode_ptr(this: *mut Self, v: *mut ThreadedListTestNode) -> bool {
        let mut current = Self::first(this);
        if current == v {
            Self::base_DropHead_f4871(this);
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

    /// Removes the element at `it`, and returns a new iterator pointing to the
    /// element following the removed element (if `it` was pointing to the last
    /// element, then `end()` is returned). The head and the tail are updated. `it`
    /// should not be `end()`. Iterators that are currently on the same element as
    /// `it` are invalidated. Other iterators are not affected. If the last element
    /// is removed, existing `end()` iterators will be invalidated.
    #[inline]
    pub unsafe fn base_RemoveAt_Iterator__8b41f(
        this: *mut Self,
        it: ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    ) -> ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits> {
        if *it.entry_ == (*this).head_ {
            Self::base_DropHead_f4871(this);
            Self::base_begin_1acd5(this)
        } else if (*this).tail_ == ThreadedListTestNode_OtherTraits::next(*it.entry_) {
            (*this).tail_ = it.entry_;
            *it.entry_ = std::ptr::null_mut::<ThreadedListTestNode>();
            Self::end(this)
        } else {
            let old_entry = *it.entry_;
            *it.entry_ = *ThreadedListTestNode_OtherTraits::next(*it.entry_);
            *ThreadedListTestNode_OtherTraits::next(old_entry) = std::ptr::null_mut::<ThreadedListTestNode>();
            ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::new_T(it.entry_)
        }
    }

    /// Slow. For testing purposes.
    #[inline]
    pub unsafe fn base_LengthForTest_9675f(this: *mut Self) -> i32 {
        let mut result: i32 = 0;
        let mut t = Self::base_begin_1acd5(this);
        while !{
            let a_1 = Self::end(this);
            t.op_eq(a_1)
        } {
            result = result.wrapping_add(1);
            ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(
                &raw mut t,
            );
        }
        result
    }

    #[inline]
    pub unsafe fn base_AtForTest_i32_ea3a1(this: *mut Self, mut i: i32) -> *mut ThreadedListTestNode {
        let mut t = Self::base_begin_1acd5(this);
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(
                &raw mut t,
            );
        }
        *ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(&raw mut t)
    }

    #[inline]
    pub unsafe fn base_Verify_const_83019(this: *const Self) -> bool {
        let mut last = Self::first(this);
        if last.is_null() {
            let _cmp = base_CmpEQImpl_T_T_424_b3773::<*mut ThreadedListTestNode, *mut ThreadedListTestNode>(
                &raw const (*this).head_,
                (*(this as *mut Self)).tail_,
            );
            rt::check!(_cmp, V8_Fatal, c"&head_ == tail_");
        } else {
            while !(*ThreadedListTestNode_OtherTraits::next(last)).is_null() {
                last = *ThreadedListTestNode_OtherTraits::next(last);
            }
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<*mut ThreadedListTestNode>(
                ThreadedListTestNode_OtherTraits::next(last),
                (*(this as *mut Self)).tail_,
            );
            rt::check!(_cmp, V8_Fatal, c"TLTraits::next(last) == tail_");
        }
        true
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase {
    #[inline]
    pub unsafe fn base_Add_ThreadedListTestNode_ptr_4e01d(this: *mut Self, v: *mut ThreadedListTestNode) {
        Self::EnsureValidTail(this);
        *(*this).tail_ = v;
        (*this).tail_ = ThreadedListTraits::<ThreadedListTestNode>::next_ThreadedListTestNode_ptr(v);
        // Check that only one element was added (and that hasn't created a cycle).
    }

    #[inline]
    pub unsafe fn base_LengthForTest_8fa7c(this: *mut Self) -> i32 {
        let mut result: i32 = 0;
        let mut t = Self::base_begin_1acd5(this);
        while !{
            let a_1 = Self::end(this);
            t.op_eq(a_1)
        } {
            result = result.wrapping_add(1);
            ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::base_op_inc_b4a3c(&raw mut t);
        }
        result
    }

    #[inline]
    pub unsafe fn base_AtForTest_i32_9c2db(this: *mut Self, mut i: i32) -> *mut ThreadedListTestNode {
        let mut t = Self::base_begin_1acd5(this);
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::base_op_inc_b4a3c(&raw mut t);
        }
        *ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_::op_deref(&raw mut t)
    }

    #[inline]
    pub unsafe fn base_Verify_const_3fe4a(this: *const Self) -> bool {
        let mut last = Self::first(this);
        if last.is_null() {
            let _cmp = base_CmpEQImpl_T_T_424_b3773::<*mut ThreadedListTestNode, *mut ThreadedListTestNode>(
                &raw const (*this).head_,
                (*(this as *mut Self)).tail_,
            );
            rt::check!(_cmp, V8_Fatal, c"&head_ == tail_");
        } else {
            while !(*ThreadedListTraits::<ThreadedListTestNode>::next_ThreadedListTestNode_ptr(last)).is_null() {
                last = *ThreadedListTraits::<ThreadedListTestNode>::next_ThreadedListTestNode_ptr(last);
            }
            let _cmp = base_CmpEQImpl_T_T_424_a67a9::<*mut ThreadedListTestNode>(
                ThreadedListTraits::<ThreadedListTestNode>::next_ThreadedListTestNode_ptr(last),
                (*(this as *mut Self)).tail_,
            );
            rt::check!(_cmp, V8_Fatal, c"TLTraits::next(last) == tail_");
        }
        true
    }
}

impl ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits> {
    #[inline]
    pub unsafe fn base_op_inc_1f8bc(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTestNode_OtherTraits::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_ThreadedListTestNode_EmptyBase_Iterator_ {
    #[inline]
    pub unsafe fn base_op_inc_b4a3c(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTraits::<ThreadedListTestNode>::next_ThreadedListTestNode_ptr(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_ConstIterator<ThreadedListTestNode, ThreadedListTestNode_OtherTraits> {
    #[inline]
    pub unsafe fn base_op_inc_3e14b(this: *mut Self) -> *mut Self {
        (*this).entry_ = ThreadedListTestNode_OtherTraits::next(*(*this).entry_);
        this
    }
}

impl ThreadedListBase_Declaration_EmptyBase {
    #[inline]
    pub unsafe fn base_LengthForTest_116c4(this: *mut Self) -> i32 {
        let mut result: i32 = 0;
        let mut t = Self::base_begin_1acd5(this);
        while !{
            let a_1 = Self::end(this);
            t.op_eq(a_1)
        } {
            result = result.wrapping_add(1);
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut t);
        }
        result
    }

    #[inline]
    pub unsafe fn base_AtForTest_i32_aee61(this: *mut Self, mut i: i32) -> *mut Declaration {
        let mut t = Self::base_begin_1acd5(this);
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut t);
        }
        *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut t)
    }
}
