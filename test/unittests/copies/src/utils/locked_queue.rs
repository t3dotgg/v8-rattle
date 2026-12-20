// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::lib::__atomic::atomic::{__atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::utils::allocation::Malloced;
use crate::test_::unittests::copies::src::base::atomic_utils::AtomicValue_Node_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_i32_Node {
    pub value: i32,
    pub next: AtomicValue_Node_ptr,
}

impl LockedQueue_i32_Node {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0, next: AtomicValue_Node_ptr::new(std::ptr::null_mut::<Self>()) } }
}

impl LockedQueue_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = atomic_usize::new();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_i32_Node>()) as *mut LockedQueue_i32_Node,
            LockedQueue_i32_Node::new(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        atomic_usize::op_assign(&raw mut (*this).size_, 0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_i32_Node = std::ptr::null_mut::<LockedQueue_i32_Node>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = AtomicValue_Node_ptr::Value(&raw const (*cur_node).next);
            if !old_node.is_null() {
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, record: i32) {
        let n: *mut LockedQueue_i32_Node = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_i32_Node>()) as *mut LockedQueue_i32_Node,
            LockedQueue_i32_Node::new(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex_));
            __atomic_base_usize_1::op_post_inc(&raw mut (*this).size_.base, 0);
            AtomicValue_Node_ptr::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }

    #[inline]
    pub unsafe fn Dequeue(this: *mut Self, record: *mut i32) -> bool {
        let mut old_head: *mut LockedQueue_i32_Node = std::ptr::null_mut::<LockedQueue_i32_Node>();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node = AtomicValue_Node_ptr::Value(&raw const (*(*this).head_).next);
            if next_node.is_null() {
                return false;
            }
            *record = (*next_node).value;
            (*this).head_ = next_node;
            let old_size = __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex_));
        AtomicValue_Node_ptr::Value(&raw const (*(*this).head_).next).is_null()
    }

    #[inline]
    pub unsafe fn Peek(this: *const Self, record: *mut i32) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex_));
        let next_node = AtomicValue_Node_ptr::Value(&raw const (*(*this).head_).next);
        if next_node.is_null() {
            return false;
        }
        *record = (*next_node).value;
        true
    }
}

// Simple lock-based unbounded size queue (multi producer; multi consumer) based
// on "Simple, Fast, and Practical Non-Blocking and Blocking Concurrent Queue
// Algorithms" by M. Scott and M. Michael.
// See:
// https://www.cs.rochester.edu/research/synchronization/pseudocode/queues.html
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_i32 {
    pub head_mutex_: Mutex,
    pub tail_mutex_: Mutex,
    pub head_: *mut LockedQueue_i32_Node,
    pub tail_: *mut LockedQueue_i32_Node,
    pub size_: atomic_usize,
}

impl rt::Destroy for LockedQueue_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockedQueue_i32) { LockedQueue_i32::dtor(this) }
}
