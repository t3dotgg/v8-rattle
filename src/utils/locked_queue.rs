// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/locked-queue-inl.h, src/utils/locked-queue.h

use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::{Call, default_delete, unique_ptr};
use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelperPtr};
use crate::src::base::logging::check_not_null;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::profiler::cpu_profiler::{CodeEventRecordType, CodeEventsContainer, TickSampleEventRecord};
use crate::src::utils::allocation::Malloced;
use rt::{Place as _, Ptr, Text as _};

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
    pub head: Ptr<LockedQueueNode<Record>>,
    pub tail: Ptr<LockedQueueNode<Record>>,
    pub size: atomic<usize, __atomic_base<usize>>,
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueueNode<Record> {
    pub value: Record,
    pub next: AtomicValue<Ptr<LockedQueueNode<Record>>>,
}

impl<T: Copy> LockedQueueNode<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        default_delete<T>: Call<T, (), (), ()>,
    {
        self.value.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: unique_ptr::new(),
            next: AtomicValue::<Ptr<LockedQueueNode<unique_ptr<T, default_delete<T>>>>>::new::<
                AtomicValueCastHelperPtr<Ptr<LockedQueueNode<unique_ptr<T, default_delete<T>>>>>,
            >(Ptr::null()),
        }
    }
}

impl LockedQueueNode<CodeEventsContainer> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            value: rt::room!(CodeEventsContainer),
            next: rt::room!(AtomicValue<Ptr<LockedQueueNode<CodeEventsContainer>>>),
        };
        this.value.construct(CodeEventRecordType::NoEvent);
        this.next = AtomicValue::<Ptr<LockedQueueNode<CodeEventsContainer>>>::new::<
            AtomicValueCastHelperPtr<Ptr<LockedQueueNode<CodeEventsContainer>>>,
        >(Ptr::null());
        this
    }
}

impl LockedQueueNode<TickSampleEventRecord> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.value.construct();
        self.m().next = AtomicValue::<Ptr<LockedQueueNode<TickSampleEventRecord>>>::new::<
            AtomicValueCastHelperPtr<Ptr<LockedQueueNode<TickSampleEventRecord>>>,
        >(Ptr::null());
    }
}

#[cfg(feature = "unittests")]
rt::forward!(LockedQueueNode<i32> as New: new() -> Self = Self::new);

impl<T: Copy> New for LockedQueueNode<unique_ptr<T, default_delete<T>>> {
    #[inline(always)]
    unsafe fn new() -> Self { LockedQueueNode::<unique_ptr<T, default_delete<T>>>::new() }
}

rt::forward!(LockedQueueNode<CodeEventsContainer> as New: new() -> Self = Self::new);

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl<Record: Copy> LockedQueue<Record> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        LockedQueueNode<Record>: New,
    {
        self.head_mutex.construct();
        self.tail_mutex.construct();
        self.m().size = atomic::<usize, __atomic_base<usize>>::new();
        self.m().head = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<Record>>()).cast::<LockedQueueNode<Record>>(),
            <LockedQueueNode<Record> as New>::new(),
        );
        check_not_null!(self.head, c"(head_) != nullptr");
        self.m().tail = self.head;
        self.size.assign(0);
    }

    #[inline]
    pub unsafe fn destroy_2(&self) {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: Ptr<LockedQueueNode<Record>> = Ptr::null();
        let mut cur_node = self.head;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = cur_node.next.value();
            if !old_node.is_null() {
                Malloced::operator_delete(old_node.cast());
            }
        }
        self.tail_mutex.destroy();
        self.head_mutex.destroy();
    }

    #[inline]
    pub unsafe fn enqueue_2(&self, record: Record)
    where
        LockedQueueNode<Record>: New,
    {
        let n = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<Record>>()).cast::<LockedQueueNode<Record>>(),
            <LockedQueueNode<Record> as New>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        n.m().value = record;
        let _guard = rt::scoped(MutexGuard::new(self.tail_mutex.p()));
        self.size.post_inc(0);
        self.tail.next.set_value::<AtomicValueCastHelperPtr<Ptr<LockedQueueNode<Record>>>>(n);
        self.m().tail = n;
    }

    #[inline]
    pub unsafe fn dequeue_ptr(&self, record: Ptr<Record>) -> bool {
        let old_head: Ptr<LockedQueueNode<Record>>;
        {
            let _guard = rt::scoped(MutexGuard::new(self.head_mutex.p()));
            old_head = self.head;
            let next_node = self.head.next.value();
            if next_node.is_null() {
                return false;
            }
            *record.m() = next_node.value;
            self.m().head = next_node;
            self.size.fetch_sub(1, MEMORY_ORDER_SEQ_CST);
            // DCHECK_GT(old_size, 0);
        }
        if !old_head.is_null() {
            Malloced::operator_delete(old_head.cast());
        }
        true
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.head_mutex.p()));
        self.head.next.value().is_null()
    }

    #[inline]
    pub unsafe fn peek(&self, record: Ptr<Record>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.head_mutex.p()));
        let next_node = self.head.next.value();
        if next_node.is_null() {
            return false;
        }
        *record.m() = next_node.value;
        true
    }
}

impl LockedQueue<TickSampleEventRecord> {
    #[inline]
    pub unsafe fn construct_tick_sample_event_record(&self) {
        self.head_mutex.construct();
        self.tail_mutex.construct();
        self.m().size = atomic::<usize, __atomic_base<usize>>::new();
        let p = Malloced::operator_new(size_of::<LockedQueueNode<TickSampleEventRecord>>())
            .cast::<LockedQueueNode<TickSampleEventRecord>>();
        p.construct();
        self.m().head = p;
        check_not_null!(self.head, c"(head_) != nullptr");
        self.m().tail = self.head;
        self.size.assign(0);
    }

    #[inline]
    pub unsafe fn enqueue(&self, record: TickSampleEventRecord) {
        let n = Malloced::operator_new(size_of::<LockedQueueNode<TickSampleEventRecord>>())
            .cast::<LockedQueueNode<TickSampleEventRecord>>();
        n.construct();
        check_not_null!(n, c"(n) != nullptr");
        n.m().value = record;
        let _guard = rt::scoped(MutexGuard::new(self.tail_mutex.p()));
        self.size.post_inc(0);
        self.tail.next.set_value::<AtomicValueCastHelperPtr<Ptr<LockedQueueNode<TickSampleEventRecord>>>>(n);
        self.m().tail = n;
    }
}

impl<T: Copy> LockedQueue<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        default_delete<T>: Call<T, (), (), ()>,
    {
        // Destroy all remaining nodes. Note that we do not destroy the actual values.
        let mut old_node: Ptr<LockedQueueNode<unique_ptr<T, default_delete<T>>>> = Ptr::null();
        let mut cur_node = self.head;
        while !cur_node.is_null() {
            old_node = cur_node;
            cur_node = cur_node.next.value();
            if !old_node.is_null() {
                old_node.destroy();
                Malloced::operator_delete(old_node.cast());
            }
        }
        self.tail_mutex.destroy();
        self.head_mutex.destroy();
    }

    #[inline]
    pub unsafe fn enqueue(&self, mut record: unique_ptr<T, default_delete<T>>)
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        default_delete<T>: Call<T, (), (), ()>,
    {
        let _record = rt::guard(record.p());
        let n = rt::new_at(
            Malloced::operator_new(size_of::<LockedQueueNode<unique_ptr<T, default_delete<T>>>>())
                .cast::<LockedQueueNode<unique_ptr<T, default_delete<T>>>>(),
            LockedQueueNode::<unique_ptr<T, default_delete<T>>>::new(),
        );
        check_not_null!(n, c"(n) != nullptr");
        n.value.assign_move::<(), (), ()>(record.p());
        let _guard = rt::scoped(MutexGuard::new(self.tail_mutex.p()));
        self.size.post_inc(0);
        self.tail.next.set_value::<AtomicValueCastHelperPtr<Ptr<LockedQueueNode<unique_ptr<T, default_delete<T>>>>>>(n);
        self.m().tail = n;
    }

    #[inline]
    pub unsafe fn dequeue(&self, record: Ptr<unique_ptr<T, default_delete<T>>>) -> bool
    where
        default_delete<T>: Call<T, (), (), ()>,
    {
        let old_head: Ptr<LockedQueueNode<unique_ptr<T, default_delete<T>>>>;
        {
            let _guard = rt::scoped(MutexGuard::new(self.head_mutex.p()));
            old_head = self.head;
            let next_node = self.head.next.value();
            if next_node.is_null() {
                return false;
            }
            record.assign_move::<(), (), ()>(next_node.value.p());
            self.m().head = next_node;
            self.size.fetch_sub(1, MEMORY_ORDER_SEQ_CST);
            // DCHECK_GT(old_size, 0);
        }
        if !old_head.is_null() {
            old_head.destroy();
            Malloced::operator_delete(old_head.cast());
        }
        true
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size.to_value() }
}
