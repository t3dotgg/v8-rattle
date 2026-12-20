// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::src::base::atomic_utils::AtomicValue;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::locked_queue::{LockedQueue, LockedQueue_Node};

impl LockedQueue_Node<i32> {
    #[inline]
    pub unsafe fn internal_new_103ef() -> Self {
        Self { value: 0, next: AtomicValue::<*mut LockedQueue_Node<i32>>::new(std::ptr::null_mut::<Self>()) }
    }
}

impl LockedQueue<i32> {
    #[inline]
    pub unsafe fn internal_ctor_f737d(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<i32>>()) as *mut LockedQueue_Node<i32>,
            LockedQueue_Node::<i32>::internal_new_103ef(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).size_, 0);
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, record: i32) {
        let n = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<i32>>()) as *mut LockedQueue_Node<i32>,
            LockedQueue_Node::<i32>::internal_new_103ef(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex_));
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).size_.base, 0);
            AtomicValue::<*mut LockedQueue_Node<i32>>::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }
}

/// Simple lock-based unbounded size queue (multi producer; multi consumer) based
/// on "Simple, Fast, and Practical Non-Blocking and Blocking Concurrent Queue
/// Algorithms" by M. Scott and M. Michael.
/// See:
/// https://www.cs.rochester.edu/research/synchronization/pseudocode/queues.html
impl rt::Destroy for LockedQueue<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockedQueue<i32>) { LockedQueue::<i32>::internal_dtor_3571d(this) }
}
