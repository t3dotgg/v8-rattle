// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::src::base::atomic_utils::{
    AtomicValue, AtomicValueCastHelperPtr, AtomicValueCastHelperPtrLockedQueueNode_2, AtomicValueLockedQueueNode_2,
};
use crate::src::base::logging::check_not_null;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompilerJob;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevCompilationJob;
use crate::src::profiler::cpu_profiler::{CodeEventRecordType, CodeEventsContainer, TickSampleEventRecord};
use crate::src::utils::allocation::Malloced;
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::TaskRunnerTask;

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
    pub size: atomic<usize, AtomicBaseTrue<usize>>,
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
        T: Delete<(), (), ()>,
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

impl LockedQueueNode<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>> {
    #[inline]
    pub unsafe fn destroy_baseline_batch_compiler_job(this: *mut Self) {
        unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::destroy_2::<()>(
            &raw mut (*this).value,
        );
    }
}

#[cfg(feature = "testing")]
rt::forward!(LockedQueueNode<unique_ptr<TaskRunnerTask, default_delete<TaskRunnerTask>>> as Destroy: destroy(this: *mut Self) = Self::destroy);
rt::forward!(LockedQueueNode<unique_ptr<MaglevCompilationJob, default_delete<MaglevCompilationJob>>> as Destroy: destroy(this: *mut Self) = Self::destroy);
rt::forward!(LockedQueueNode<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>> as Destroy: destroy(this: *mut Self) = LockedQueueNode::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::destroy_baseline_batch_compiler_job);

impl LockedQueueNode<CodeEventsContainer> {
    #[inline]
    pub unsafe fn new() -> Self {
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

#[cfg(feature = "unittests")]
rt::forward!(LockedQueueNode<i32> as New: new() -> Self = LockedQueueNode::<i32>::new);

impl<T: Copy> New for LockedQueueNode<unique_ptr<T, default_delete<T>>> {
    #[inline(always)]
    unsafe fn new() -> Self { LockedQueueNode::<unique_ptr<T, default_delete<T>>>::new() }
}

rt::forward!(LockedQueueNode<CodeEventsContainer> as New: new() -> Self = LockedQueueNode::<CodeEventsContainer>::new);

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<Record: Copy> LockedQueue<Record> {
    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        LockedQueueNode<Record>: New,
    {
        Mutex::construct(&raw mut (*this).head_mutex);
        Mutex::construct(&raw mut (*this).tail_mutex);
        (*this).size = atomic::<usize, AtomicBaseTrue<usize>>::new();
        (*this).head = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<Record>>()) as *mut LockedQueueNode<Record>,
            <LockedQueueNode<Record> as New>::new(),
        );
        check_not_null!((*this).head, c"(head_) != nullptr");
        (*this).tail = (*this).head;
        atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).size, 0);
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
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex));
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
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex));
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
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex));
        AtomicValue::<*mut LockedQueueNode<Record>>::value(&raw const (*(*this).head).next).is_null()
    }

    #[inline]
    pub unsafe fn peek(this: *const Self, record: *mut Record) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).head_mutex));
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
        (*this).size = atomic::<usize, AtomicBaseTrue<usize>>::new();
        let p = Malloced::operator_new(size_of::<LockedQueueNode<TickSampleEventRecord>>())
            as *mut LockedQueueNode<TickSampleEventRecord>;
        LockedQueueNode::<TickSampleEventRecord>::construct(p);
        (*this).head = p;
        check_not_null!((*this).head, c"(head_) != nullptr");
        (*this).tail = (*this).head;
        atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).size, 0);
    }

    #[inline]
    pub unsafe fn enqueue_tick_sample_event_record(this: *mut Self, record: TickSampleEventRecord) {
        let n = Malloced::operator_new(size_of::<LockedQueueNode<TickSampleEventRecord>>())
            as *mut LockedQueueNode<TickSampleEventRecord>;
        LockedQueueNode::<TickSampleEventRecord>::construct(n);
        check_not_null!(n, c"(n) != nullptr");
        (*n).value = record;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex));
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
            AtomicValue::<*mut LockedQueueNode<TickSampleEventRecord>>::set_value::<
                AtomicValueCastHelperPtr<*mut LockedQueueNode<TickSampleEventRecord>>,
            >(&raw mut (*(*this).tail).next, n);
            (*this).tail = n;
        }
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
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
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: Delete<(), (), ()>,
    {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<unique_ptr<T, default_delete<T>>>>())
                as *mut LockedQueueNode<unique_ptr<T, default_delete<T>>>,
            LockedQueueNode::<unique_ptr<T, default_delete<T>>>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        unique_ptr::<T, default_delete<T>>::assign_move::<(), (), ()>(&raw mut (*n).value, &raw mut record);
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex));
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
        T: Delete<(), (), ()>,
    {
        let old_head: *mut LockedQueueNode<unique_ptr<T, default_delete<T>>>;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex));
            old_head = (*this).head;
            let next_node = AtomicValue::<*mut LockedQueueNode<unique_ptr<T, default_delete<T>>>>::value(
                &raw const (*(*this).head).next,
            );
            if next_node.is_null() {
                return false;
            }
            unique_ptr::<T, default_delete<T>>::assign_move::<(), (), ()>(record, &raw mut (*next_node).value);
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
    pub unsafe fn size(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).size.base.base)
    }
}

impl LockedQueue<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>> {
    #[inline]
    pub unsafe fn enqueue_baseline_batch_compiler_job(
        this: *mut Self,
        mut record: unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>,
    ) {
        let _record = rt::guard(&raw mut record);
        let n = rt::new_at(
            Malloced::operator_new(size_of::<
                LockedQueueNode<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
            >())
                as *mut LockedQueueNode<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>,
            LockedQueueNode::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::assign_move_unique_ptr(
            &raw mut (*n).value,
            &raw mut record,
        );
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).tail_mutex));
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*this).size.base, 0);
            AtomicValueLockedQueueNode_2::set_value::<AtomicValueCastHelperPtrLockedQueueNode_2>(
                &raw mut (*(*this).tail).next,
                n,
            );
            (*this).tail = n;
        }
    }

    #[inline]
    pub unsafe fn dequeue_baseline_batch_compiler_job(
        this: *mut Self,
        record: *mut unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>,
    ) -> bool {
        let old_head: *mut LockedQueueNode<
            unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>,
        >;
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).head_mutex));
            old_head = (*this).head;
            let next_node = AtomicValueLockedQueueNode_2::value(&raw const (*(*this).head).next);
            if next_node.is_null() {
                return false;
            }
            unique_ptr::<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>::assign_move_unique_ptr(
                record,
                &raw mut (*next_node).value,
            );
            (*this).head = next_node;
            AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).size.base, 1, MEMORY_ORDER_SEQ_CST);
        }
        if !old_head.is_null() {
            LockedQueueNode::<unique_ptr<BaselineBatchCompilerJob, default_delete<BaselineBatchCompilerJob>>>::destroy_baseline_batch_compiler_job(old_head);
            Malloced::operator_delete(old_head as *mut rt::c_void);
        }
        true
    }
}
