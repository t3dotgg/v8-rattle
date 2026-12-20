// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_BaselineBatchCompilerJob,
    unique_ptr_MaglevCompilationJob,
};
use crate::src::base::atomic_utils::AtomicValue;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::profiler::cpu_profiler::{CodeEventsContainer, TickSampleEventRecord, code_event_record_type};
use crate::src::utils::allocation::Malloced;

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue_Node<Record> {
    pub value: Record,
    pub next: AtomicValue<*mut LockedQueue_Node<Record>>,
}

impl LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob> {
    #[inline]
    pub unsafe fn internal_dtor_1a625(this: *mut Self) {
        unique_ptr_BaselineBatchCompilerJob::__Cr_dtor_81ec7(&raw mut (*this).value);
    }
}

impl LockedQueue_Node<unique_ptr_MaglevCompilationJob> {
    #[inline]
    pub unsafe fn internal_dtor_c9a0b(this: *mut Self) {
        unique_ptr_MaglevCompilationJob::__Cr_dtor_5e206(&raw mut (*this).value);
    }
}

impl<T: Copy> LockedQueue_Node<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn internal_new_a8a61() -> Self {
        Self {
            value: __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::new_157(),
            next: AtomicValue::<*mut LockedQueue_Node<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>::new(
                std::ptr::null_mut::<Self>(),
            ),
        }
    }
}

impl LockedQueue_Node<CodeEventsContainer> {
    #[inline]
    pub unsafe fn internal_new_e0f0e() -> Self {
        let mut this = Self {
            value: rt::room!(CodeEventsContainer),
            next: rt::room!(AtomicValue<*mut LockedQueue_Node<CodeEventsContainer>>),
        };
        CodeEventsContainer::ctor(&raw mut this.value, code_event_record_type::kNoEvent);
        this.next = AtomicValue::<*mut LockedQueue_Node<CodeEventsContainer>>::new(std::ptr::null_mut::<Self>());
        this
    }
}

impl LockedQueue_Node<TickSampleEventRecord> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TickSampleEventRecord::ctor(&raw mut (*this).value);
        (*this).next = AtomicValue::<*mut LockedQueue_Node<TickSampleEventRecord>>::new(std::ptr::null_mut::<Self>());
    }
}

impl<T: Copy> LockedQueue<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>> {
    #[inline]
    pub unsafe fn internal_ctor_72ca5(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>())
                as *mut LockedQueue_Node<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            LockedQueue_Node::<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>::internal_new_a8a61(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).size_, 0);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).size_.base.base)
    }
}

impl LockedQueue<CodeEventsContainer> {
    #[inline]
    pub unsafe fn internal_ctor_b0a25(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).head_ = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<CodeEventsContainer>>())
                as *mut LockedQueue_Node<CodeEventsContainer>,
            LockedQueue_Node::<CodeEventsContainer>::internal_new_e0f0e(),
        );
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).size_, 0);
    }

    #[inline]
    pub unsafe fn Enqueue_CodeEventsContainer(this: *mut Self, record: CodeEventsContainer) {
        let n = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<CodeEventsContainer>>())
                as *mut LockedQueue_Node<CodeEventsContainer>,
            LockedQueue_Node::<CodeEventsContainer>::internal_new_e0f0e(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex_));
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).size_.base, 0);
            AtomicValue::<*mut LockedQueue_Node<CodeEventsContainer>>::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }
}

impl LockedQueue<TickSampleEventRecord> {
    #[inline]
    pub unsafe fn internal_ctor_57f32(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).head_mutex_);
        Mutex::ctor(&raw mut (*this).tail_mutex_);
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        let p_1 = Malloced::op_new(size_of::<LockedQueue_Node<TickSampleEventRecord>>())
            as *mut LockedQueue_Node<TickSampleEventRecord>;
        LockedQueue_Node::<TickSampleEventRecord>::ctor(p_1);
        (*this).head_ = p_1;
        rt::check!(!(*this).head_.is_null(), V8_Fatal, c"(head_) != nullptr");
        (*this).tail_ = (*this).head_;
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).size_, 0);
    }

    #[inline]
    pub unsafe fn Enqueue_TickSampleEventRecord(this: *mut Self, record: TickSampleEventRecord) {
        let n = Malloced::op_new(size_of::<LockedQueue_Node<TickSampleEventRecord>>())
            as *mut LockedQueue_Node<TickSampleEventRecord>;
        LockedQueue_Node::<TickSampleEventRecord>::ctor(n);
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex_));
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).size_.base, 0);
            AtomicValue::<*mut LockedQueue_Node<TickSampleEventRecord>>::SetValue(&raw mut (*(*this).tail_).next, n);
            (*this).tail_ = n;
        }
    }
}

impl<Record: Copy> LockedQueue<Record> {
    #[inline]
    pub unsafe fn internal_dtor_3571d(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_Node<Record> = std::ptr::null_mut::<LockedQueue_Node<Record>>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node =
                AtomicValue::<*mut LockedQueue_Node<Record>>::base_Value_const_969a1(&raw const (*cur_node).next);
            if !old_node.is_null() {
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }

    #[inline]
    pub unsafe fn Dequeue(this: *mut Self, record: *mut Record) -> bool {
        let old_head: *mut LockedQueue_Node<Record>;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node =
                AtomicValue::<*mut LockedQueue_Node<Record>>::base_Value_const_969a1(&raw const (*(*this).head_).next);
            if next_node.is_null() {
                return false;
            }
            *record = (*next_node).value;
            (*this).head_ = next_node;
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).head_mutex_));
        AtomicValue::<*mut LockedQueue_Node<Record>>::base_Value_const_969a1(&raw const (*(*this).head_).next).is_null()
    }

    #[inline]
    pub unsafe fn Peek(this: *const Self, record: *mut Record) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).head_mutex_));
        let next_node =
            AtomicValue::<*mut LockedQueue_Node<Record>>::base_Value_const_969a1(&raw const (*(*this).head_).next);
        if next_node.is_null() {
            return false;
        }
        *record = (*next_node).value;
        true
    }
}

impl LockedQueue<unique_ptr_BaselineBatchCompilerJob> {
    #[inline]
    pub unsafe fn internal_dtor_c4024(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob> =
            std::ptr::null_mut::<LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob>>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node =
                AtomicValue::<*mut LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob>>::base_Value_const_969a1(
                    &raw const (*cur_node).next,
                );
            if !old_node.is_null() {
                LockedQueue_Node::<unique_ptr_BaselineBatchCompilerJob>::internal_dtor_1a625(old_node);
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }

    #[inline]
    pub unsafe fn Enqueue_unique_ptr_BaselineBatchCompilerJob(
        this: *mut Self,
        mut record: unique_ptr_BaselineBatchCompilerJob,
    ) {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob>>())
                as *mut LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob>,
            LockedQueue_Node::<unique_ptr_BaselineBatchCompilerJob>::internal_new_a8a61(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        unique_ptr_BaselineBatchCompilerJob::op_assign_unique_ptr_BaselineBatchCompilerJob_ref(
            &raw mut (*n).value,
            &raw mut record,
        );
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex_));
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).size_.base, 0);
            AtomicValue::<*mut LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob>>::SetValue(
                &raw mut (*(*this).tail_).next,
                n,
            );
            (*this).tail_ = n;
        }
    }

    #[inline]
    pub unsafe fn Dequeue_unique_ptr_BaselineBatchCompilerJob_ptr(
        this: *mut Self,
        record: *mut unique_ptr_BaselineBatchCompilerJob,
    ) -> bool {
        let old_head: *mut LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob>;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node =
                AtomicValue::<*mut LockedQueue_Node<unique_ptr_BaselineBatchCompilerJob>>::base_Value_const_969a1(
                    &raw const (*(*this).head_).next,
                );
            if next_node.is_null() {
                return false;
            }
            unique_ptr_BaselineBatchCompilerJob::op_assign_unique_ptr_BaselineBatchCompilerJob_ref(
                record,
                &raw mut (*next_node).value,
            );
            (*this).head_ = next_node;
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            LockedQueue_Node::<unique_ptr_BaselineBatchCompilerJob>::internal_dtor_1a625(old_head);
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }
}

impl LockedQueue<unique_ptr_MaglevCompilationJob> {
    #[inline]
    pub unsafe fn internal_dtor_ae33b(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueue_Node<unique_ptr_MaglevCompilationJob> =
            std::ptr::null_mut::<LockedQueue_Node<unique_ptr_MaglevCompilationJob>>();
        let mut cur_node = (*this).head_;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = AtomicValue::<*mut LockedQueue_Node<unique_ptr_MaglevCompilationJob>>::base_Value_const_969a1(
                &raw const (*cur_node).next,
            );
            if !old_node.is_null() {
                LockedQueue_Node::<unique_ptr_MaglevCompilationJob>::internal_dtor_c9a0b(old_node);
                Malloced::op_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::dtor(&raw mut (*this).tail_mutex_);
        Mutex::dtor(&raw mut (*this).head_mutex_);
    }

    #[inline]
    pub unsafe fn Enqueue_unique_ptr_MaglevCompilationJob(
        this: *mut Self,
        mut record: unique_ptr_MaglevCompilationJob,
    ) {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::op_new(size_of::<LockedQueue_Node<unique_ptr_MaglevCompilationJob>>())
                as *mut LockedQueue_Node<unique_ptr_MaglevCompilationJob>,
            LockedQueue_Node::<unique_ptr_MaglevCompilationJob>::internal_new_a8a61(),
        );
        rt::check!(!n.is_null(), V8_Fatal, c"(n) != nullptr");
        unique_ptr_MaglevCompilationJob::op_assign_unique_ptr_MaglevCompilationJob_ref(
            &raw mut (*n).value,
            &raw mut record,
        );
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex_));
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*this).size_.base, 0);
            AtomicValue::<*mut LockedQueue_Node<unique_ptr_MaglevCompilationJob>>::SetValue(
                &raw mut (*(*this).tail_).next,
                n,
            );
            (*this).tail_ = n;
        }
    }

    #[inline]
    pub unsafe fn Dequeue_unique_ptr_MaglevCompilationJob_ptr(
        this: *mut Self,
        record: *mut unique_ptr_MaglevCompilationJob,
    ) -> bool {
        let old_head: *mut LockedQueue_Node<unique_ptr_MaglevCompilationJob>;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).head_mutex_));
            old_head = (*this).head_;
            let next_node =
                AtomicValue::<*mut LockedQueue_Node<unique_ptr_MaglevCompilationJob>>::base_Value_const_969a1(
                    &raw const (*(*this).head_).next,
                );
            if next_node.is_null() {
                return false;
            }
            unique_ptr_MaglevCompilationJob::op_assign_unique_ptr_MaglevCompilationJob_ref(
                record,
                &raw mut (*next_node).value,
            );
            (*this).head_ = next_node;
            __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(&raw mut (*this).size_.base, 1, memory_order_seq_cst);
        }
        if !old_head.is_null() {
            LockedQueue_Node::<unique_ptr_MaglevCompilationJob>::internal_dtor_c9a0b(old_head);
            Malloced::op_delete(old_head as *mut rt::c_void);
        }
        true
    }
}

/// Simple lock-based unbounded size queue (multi producer; multi consumer) based
/// on "Simple, Fast, and Practical Non-Blocking and Blocking Concurrent Queue
/// Algorithms" by M. Scott and M. Michael.
/// See:
/// https://www.cs.rochester.edu/research/synchronization/pseudocode/queues.html
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue<Record> {
    pub head_mutex_: Mutex,
    pub tail_mutex_: Mutex,
    pub head_: *mut LockedQueue_Node<Record>,
    pub tail_: *mut LockedQueue_Node<Record>,
    pub size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}
