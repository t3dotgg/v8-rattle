// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h
// What libv8.so has in another form than src/utils/locked_queue.rs, or alone.

use super::*;
use crate::lib::memory::Call_2;

impl<T: Copy> LockedQueueNode<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).value);
    }
}

impl<T: Copy> LockedQueue<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn enqueue_unique_ptr(this: *mut Self, mut record: unique_ptr<T, default_delete<T>>)
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<unique_ptr<T, default_delete<T>>>>())
                as *mut LockedQueueNode<unique_ptr<T, default_delete<T>>>,
            LockedQueueNode::<unique_ptr<T, default_delete<T>>>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        unique_ptr::assign_move::<(), (), ()>(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex));
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
            AtomicValue::set_value::<AtomicValueCastHelperPtr<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>>(
                &raw mut (*(*this).tail).next,
                n,
            );
            (*this).tail = n;
        }
    }

    #[inline]
    pub unsafe fn dequeue(this: *mut Self, record: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        default_delete<T>: Call_2<*mut T, (), (), ()>,
    {
        let old_head: *mut LockedQueueNode<unique_ptr<T, default_delete<T>>>;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex));
            old_head = (*this).head;
            let next_node = AtomicValue::value(&raw const (*(*this).head).next);
            if next_node.is_null() {
                return false;
            }
            unique_ptr::assign_move::<(), (), ()>(record, &raw mut (*next_node).value);
            (*this).head = next_node;
            AtomicBaseTrue::fetch_sub(&raw mut (*this).size.base, 1, MEMORY_ORDER_SEQ_CST);
        }
        if !old_head.is_null() {
            LockedQueueNode::<unique_ptr<T, default_delete<T>>>::destroy(old_head);
            Malloced::operator_delete(old_head as *mut rt::c_void);
        }
        true
    }
}
