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
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_Task;
use crate::test_::common::copies::src::base::atomic_utils::AtomicValue_Node_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_unique_ptr_Task_Node {
    pub value: unique_ptr_Task,
    pub next: AtomicValue_Node_ptr,
}

impl LockedQueue_unique_ptr_Task_Node {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Task::dtor(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: unique_ptr_Task::new_default_delete_Task_0(),
            next: AtomicValue_Node_ptr::new(std::ptr::null_mut::<Self>()),
        }
    }
}

impl LockedQueue_unique_ptr_Task {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = atomic_usize::new();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_unique_ptr_Task_Node>()) as *mut LockedQueue_unique_ptr_Task_Node,
            LockedQueue_unique_ptr_Task_Node::new(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        atomic_usize::op_assign(&raw mut (*this).size_, 0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_unique_ptr_Task_Node =
            std::ptr::null_mut::<LockedQueue_unique_ptr_Task_Node>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = AtomicValue_Node_ptr::Value(&raw const (*cur_node).next);
            if !old_node.is_null() {
                LockedQueue_unique_ptr_Task_Node::dtor(old_node);
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, mut record: unique_ptr_Task) {
        let _record = rt::guard(&raw mut record);
        let n: *mut LockedQueue_unique_ptr_Task_Node = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_unique_ptr_Task_Node>()) as *mut LockedQueue_unique_ptr_Task_Node,
            LockedQueue_unique_ptr_Task_Node::new(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        unique_ptr_Task::op_assign(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex_));
            __atomic_base_usize_1::op_post_inc(&raw mut (*this).size_.base, 0);
            AtomicValue_Node_ptr::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }

    #[inline]
    pub unsafe fn Dequeue(this: *mut Self, record: *mut unique_ptr_Task) -> bool {
        let mut old_head: *mut LockedQueue_unique_ptr_Task_Node =
            std::ptr::null_mut::<LockedQueue_unique_ptr_Task_Node>();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node = AtomicValue_Node_ptr::Value(&raw const (*(*this).head_).next);
            if next_node.is_null() {
                return false;
            }
            unique_ptr_Task::op_assign(record, &raw mut (*next_node).value);
            (*this).head_ = next_node;
            let old_size = __atomic_base_usize_1::fetch_sub(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            LockedQueue_unique_ptr_Task_Node::dtor(old_head);
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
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
pub struct LockedQueue_unique_ptr_Task {
    pub head_mutex_: Mutex,
    pub tail_mutex_: Mutex,
    pub head_: *mut LockedQueue_unique_ptr_Task_Node,
    pub tail_: *mut LockedQueue_unique_ptr_Task_Node,
    pub size_: atomic_usize,
}
