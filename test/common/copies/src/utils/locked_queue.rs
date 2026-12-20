// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h

use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_e37ca;
use crate::src::base::atomic_utils::AtomicValue;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::locked_queue::{LockedQueue, LockedQueue_Node};

impl LockedQueue_Node<__Cr_unique_ptr_Task_e37ca> {
    #[inline]
    pub unsafe fn internal_dtor_2d1d3(this: *mut Self) {
        __Cr_unique_ptr_Task_e37ca::__Cr_dtor_145d3(&raw mut (*this).value);
    }
}

impl LockedQueue<__Cr_unique_ptr_Task_e37ca> {
    #[inline]
    pub unsafe fn internal_dtor_1b6aa(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_Node<__Cr_unique_ptr_Task_e37ca> =
            std::ptr::null_mut::<LockedQueue_Node<__Cr_unique_ptr_Task_e37ca>>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = AtomicValue::<*mut LockedQueue_Node<__Cr_unique_ptr_Task_e37ca>>::base_Value_const_969a1(
                &raw const (*cur_node).next,
            );
            if !old_node.is_null() {
                LockedQueue_Node::<__Cr_unique_ptr_Task_e37ca>::internal_dtor_2d1d3(old_node);
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }

    #[inline]
    pub unsafe fn Enqueue_unique_ptr_Task(this: *mut Self, mut record: __Cr_unique_ptr_Task_e37ca) {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<__Cr_unique_ptr_Task_e37ca>>())
                as *mut LockedQueue_Node<__Cr_unique_ptr_Task_e37ca>,
            LockedQueue_Node::<__Cr_unique_ptr_Task_e37ca>::internal_new_a8a61(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        __Cr_unique_ptr_Task_e37ca::__Cr_op_assign_unique_ptr_Task_ref_78913(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex_));
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).size_.base, 0);
            AtomicValue::<*mut LockedQueue_Node<__Cr_unique_ptr_Task_e37ca>>::SetValue(
                &raw mut (*(*this).tail_).next,
                n,
            );
            (*this).tail_ = n;
        }
    }

    #[inline]
    pub unsafe fn Dequeue_unique_ptr_Task_ptr(this: *mut Self, record: *mut __Cr_unique_ptr_Task_e37ca) -> bool {
        let old_head: *mut LockedQueue_Node<__Cr_unique_ptr_Task_e37ca>;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node = AtomicValue::<*mut LockedQueue_Node<__Cr_unique_ptr_Task_e37ca>>::base_Value_const_969a1(
                &raw const (*(*this).head_).next,
            );
            if next_node.is_null() {
                return false;
            }
            __Cr_unique_ptr_Task_e37ca::__Cr_op_assign_unique_ptr_Task_ref_78913(record, &raw mut (*next_node).value);
            (*this).head_ = next_node;
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            LockedQueue_Node::<__Cr_unique_ptr_Task_e37ca>::internal_dtor_2d1d3(old_head);
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }
}
