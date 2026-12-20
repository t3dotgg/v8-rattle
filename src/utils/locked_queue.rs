// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::lib::atomic::{AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_SEQ_CST};
use crate::lib::memory::{
    Reset, UniquePtrBaselineBatchCompilerJob, UniquePtrMaglevCompilationJob, default_delete, unique_ptr,
};
use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelperPtr};
use crate::src::base::logging::check_not_null;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::profiler::cpu_profiler::{CodeEventRecordType, CodeEventsContainer, TickSampleEventRecord};
use crate::src::utils::allocation::Malloced;
#[cfg(feature = "testing")]
use crate::lib::memory::UniquePtrTaskRunnerTask;

/// Simple lock-based unbounded size queue (multi producer; multi consumer) based
/// on "Simple, Fast, and Practical Non-Blocking and Blocking Concurrent Queue
/// Algorithms" by M. Scott and M. Michael.
/// See:
/// https://www.cs.rochester.edu/research/synchronization/pseudocode/queues.html
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueue<Record> {
    pub head_mutex: Mutex,
    pub tail_mutex: Mutex,
    pub head: *mut LockedQueueNode<Record>,
    pub tail: *mut LockedQueueNode<Record>,
    pub size: AtomicUsize,
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueueNode<Record> {
    pub value: Record,
    pub next: AtomicValue<*mut LockedQueueNode<Record>>,
}

impl<T: Copy> LockedQueueNode<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
    {
        unique_ptr::<T, default_delete<T>>::destroy::<(), (), ()>(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: unique_ptr::<T, default_delete<T>>::new(),
            next: AtomicValue::<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>::new::<
                AtomicValueCastHelperPtr<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>,
            >(std::ptr::null_mut::<Self>()),
        }
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl LockedQueueNode<UniquePtrBaselineBatchCompilerJob> {
    #[inline]
    pub unsafe fn destroy_baseline_batch_compiler_job(this: *mut Self) {
        UniquePtrBaselineBatchCompilerJob::destroy_2::<()>(&raw mut (*this).value);
    }
}

#[cfg(feature = "testing")]
impl Destroy for LockedQueueNode<UniquePtrTaskRunnerTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LockedQueueNode::<UniquePtrTaskRunnerTask>::destroy(this) }
}

impl Destroy for LockedQueueNode<UniquePtrMaglevCompilationJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LockedQueueNode::<UniquePtrMaglevCompilationJob>::destroy(this) }
}

impl Destroy for LockedQueueNode<UniquePtrBaselineBatchCompilerJob> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        LockedQueueNode::<UniquePtrBaselineBatchCompilerJob>::destroy_baseline_batch_compiler_job(this)
    }
}

impl LockedQueueNode<CodeEventsContainer> {
    #[inline]
    pub unsafe fn new_code_events_container() -> Self {
        let mut this = Self {
            value: rt::room!(CodeEventsContainer),
            next: rt::room!(AtomicValue<*mut LockedQueueNode<CodeEventsContainer>>),
        };
        CodeEventsContainer::construct(&raw mut this.value, CodeEventRecordType::NoEvent);
        this.next = AtomicValue::<*mut LockedQueueNode<CodeEventsContainer>>::new::<
            AtomicValueCastHelperPtr<*mut LockedQueueNode<CodeEventsContainer>>,
        >(std::ptr::null_mut::<Self>());
        this
    }
}

impl LockedQueueNode<TickSampleEventRecord> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TickSampleEventRecord::construct(&raw mut (*this).value);
        (*this).next = AtomicValue::<*mut LockedQueueNode<TickSampleEventRecord>>::new::<
            AtomicValueCastHelperPtr<*mut LockedQueueNode<TickSampleEventRecord>>,
        >(std::ptr::null_mut::<Self>());
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
impl New for LockedQueueNode<i32> {
    #[inline(always)]
    unsafe fn new() -> Self { LockedQueueNode::<i32>::new_i32() }
}

impl<T: Copy> New for LockedQueueNode<unique_ptr<T, default_delete<T>>> {
    #[inline(always)]
    unsafe fn new() -> Self { LockedQueueNode::<unique_ptr<T, default_delete<T>>>::new() }
}

impl New for LockedQueueNode<CodeEventsContainer> {
    #[inline(always)]
    unsafe fn new() -> Self { LockedQueueNode::<CodeEventsContainer>::new_code_events_container() }
}

impl<Record: Copy> LockedQueue<Record> {
    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        LockedQueueNode<Record>: New,
    {
        Mutex::construct(&raw mut (*this).head_mutex);
        Mutex::construct(&raw mut (*this).tail_mutex);
        (*this).size = AtomicUsize::new();
        (*this).head = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<Record>>()) as *mut LockedQueueNode<Record>,
            <LockedQueueNode<Record> as New>::new(),
        );
        check_not_null!((*this).head, c"(head_) != nullptr");
        (*this).tail = (*this).head;
        AtomicUsize::assign(&raw mut (*this).size, 0);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueueNode<Record> = std::ptr::null_mut::<LockedQueueNode<Record>>();
        let mut cur_node = (*this).head;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = AtomicValue::<*mut LockedQueueNode<Record>>::value(&raw const (*cur_node).next);
            if !old_node.is_null() {
                Malloced::operator_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::destroy(&raw mut (*this).tail_mutex);
        Mutex::destroy(&raw mut (*this).head_mutex);
    }

    #[inline]
    pub unsafe fn enqueue(this: *mut Self, record: Record)
    where
        LockedQueueNode<Record>: New,
    {
        let n = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<Record>>()) as *mut LockedQueueNode<Record>,
            <LockedQueueNode<Record> as New>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex));
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
            AtomicValue::<*mut LockedQueueNode<Record>>::set_value::<
                AtomicValueCastHelperPtr<*mut LockedQueueNode<Record>>,
            >(&raw mut (*(*this).tail).next, n);
            (*this).tail = n;
        }
    }

    #[inline]
    pub unsafe fn dequeue_ptr(this: *mut Self, record: *mut Record) -> bool {
        let old_head: *mut LockedQueueNode<Record>;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).head_mutex));
            old_head = (*this).head;
            let next_node = AtomicValue::<*mut LockedQueueNode<Record>>::value(&raw const (*(*this).head).next);
            if next_node.is_null() {
                return false;
            }
            *record = (*next_node).value;
            (*this).head = next_node;
            AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, 1, MEMORY_ORDER_SEQ_CST);
        }
        if !old_head.is_null() {
            Malloced::operator_delete(old_head as *mut rt::c_void);
        }
        true
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).head_mutex));
        AtomicValue::<*mut LockedQueueNode<Record>>::value(&raw const (*(*this).head).next).is_null()
    }

    #[inline]
    pub unsafe fn peek(this: *const Self, record: *mut Record) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).head_mutex));
        let next_node = AtomicValue::<*mut LockedQueueNode<Record>>::value(&raw const (*(*this).head).next);
        if next_node.is_null() {
            return false;
        }
        *record = (*next_node).value;
        true
    }
}

impl LockedQueue<TickSampleEventRecord> {
    #[inline]
    pub unsafe fn construct_tick_sample_event_record(this: *mut Self) {
        Mutex::construct(&raw mut (*this).head_mutex);
        Mutex::construct(&raw mut (*this).tail_mutex);
        (*this).size = AtomicUsize::new();
        let p = Malloced::operator_new(size_of::<LockedQueueNode<TickSampleEventRecord>>())
            as *mut LockedQueueNode<TickSampleEventRecord>;
        LockedQueueNode::<TickSampleEventRecord>::construct(p);
        (*this).head = p;
        check_not_null!((*this).head, c"(head_) != nullptr");
        (*this).tail = (*this).head;
        AtomicUsize::assign(&raw mut (*this).size, 0);
    }

    #[inline]
    pub unsafe fn enqueue_tick_sample_event_record(this: *mut Self, record: TickSampleEventRecord) {
        let n = Malloced::operator_new(size_of::<LockedQueueNode<TickSampleEventRecord>>())
            as *mut LockedQueueNode<TickSampleEventRecord>;
        LockedQueueNode::<TickSampleEventRecord>::construct(n);
        check_not_null!(n, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex));
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
            AtomicValue::<*mut LockedQueueNode<TickSampleEventRecord>>::set_value::<
                AtomicValueCastHelperPtr<*mut LockedQueueNode<TickSampleEventRecord>>,
            >(&raw mut (*(*this).tail).next, n);
            (*this).tail = n;
        }
    }
}

impl<T: Copy> LockedQueue<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        LockedQueueNode<unique_ptr<T, default_delete<T>>>: Destroy,
    {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: *mut LockedQueueNode<unique_ptr<T, default_delete<T>>> =
            std::ptr::null_mut::<LockedQueueNode<unique_ptr<T, default_delete<T>>>>();
        let mut cur_node = (*this).head;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = AtomicValue::<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>::value(
                &raw const (*cur_node).next,
            );
            if !old_node.is_null() {
                <LockedQueueNode<unique_ptr<T, default_delete<T>>> as Destroy>::destroy(old_node);
                Malloced::operator_delete(old_node as *mut rt::c_void);
            }
        }
        Mutex::destroy(&raw mut (*this).tail_mutex);
        Mutex::destroy(&raw mut (*this).head_mutex);
    }

    #[inline]
    pub unsafe fn enqueue_unique_ptr(this: *mut Self, mut record: unique_ptr<T, default_delete<T>>)
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
    {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<unique_ptr<T, default_delete<T>>>>())
                as *mut LockedQueueNode<unique_ptr<T, default_delete<T>>>,
            LockedQueueNode::<unique_ptr<T, default_delete<T>>>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        unique_ptr::<T, default_delete<T>>::assign_move::<(), ()>(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex));
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
            AtomicValue::<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>::set_value::<
                AtomicValueCastHelperPtr<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>,
            >(&raw mut (*(*this).tail).next, n);
            (*this).tail = n;
        }
    }

    #[inline]
    pub unsafe fn dequeue(this: *mut Self, record: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        unique_ptr<T, default_delete<T>>: Reset<T, (), (), ()>,
    {
        let old_head: *mut LockedQueueNode<unique_ptr<T, default_delete<T>>>;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).head_mutex));
            old_head = (*this).head;
            let next_node = AtomicValue::<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>::value(
                &raw const (*(*this).head).next,
            );
            if next_node.is_null() {
                return false;
            }
            unique_ptr::<T, default_delete<T>>::assign_move::<(), ()>(record, &raw mut (*next_node).value);
            (*this).head = next_node;
            AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, 1, MEMORY_ORDER_SEQ_CST);
        }
        if !old_head.is_null() {
            LockedQueueNode::<unique_ptr<T, default_delete<T>>>::destroy(old_head);
            Malloced::operator_delete(old_head as *mut rt::c_void);
        }
        true
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { AtomicBaseUsize::to_usize(&raw const (*this).size.base.base) }
}

impl LockedQueue<UniquePtrBaselineBatchCompilerJob> {
    #[inline]
    pub unsafe fn enqueue_baseline_batch_compiler_job(this: *mut Self, mut record: UniquePtrBaselineBatchCompilerJob) {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<UniquePtrBaselineBatchCompilerJob>>())
                as *mut LockedQueueNode<UniquePtrBaselineBatchCompilerJob>,
            LockedQueueNode::<UniquePtrBaselineBatchCompilerJob>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        UniquePtrBaselineBatchCompilerJob::assign_move_unique_ptr_move(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).tail_mutex));
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
            AtomicValue::<*mut LockedQueueNode<UniquePtrBaselineBatchCompilerJob>>::set_value::<
                AtomicValueCastHelperPtr<*mut LockedQueueNode<UniquePtrBaselineBatchCompilerJob>>,
            >(&raw mut (*(*this).tail).next, n);
            (*this).tail = n;
        }
    }

    #[inline]
    pub unsafe fn dequeue_baseline_batch_compiler_job(
        this: *mut Self,
        record: *mut UniquePtrBaselineBatchCompilerJob,
    ) -> bool {
        let old_head: *mut LockedQueueNode<UniquePtrBaselineBatchCompilerJob>;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).head_mutex));
            old_head = (*this).head;
            let next_node = AtomicValue::<*mut LockedQueueNode<UniquePtrBaselineBatchCompilerJob>>::value(
                &raw const (*(*this).head).next,
            );
            if next_node.is_null() {
                return false;
            }
            UniquePtrBaselineBatchCompilerJob::assign_move_unique_ptr_move(record, &raw mut (*next_node).value);
            (*this).head = next_node;
            AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, 1, MEMORY_ORDER_SEQ_CST);
        }
        if !old_head.is_null() {
            LockedQueueNode::<UniquePtrBaselineBatchCompilerJob>::destroy_baseline_batch_compiler_job(old_head);
            Malloced::operator_delete(old_head as *mut rt::c_void);
        }
        true
    }
}
