// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/circular-queue-inl.h, src/profiler/circular-queue.h

use crate::src::base::atomicops::{acquire_load_i32, release_store_i32, seq_cst_memory_fence};
use crate::src::profiler::cpu_profiler::TickSampleEventRecord;
use rt::{Place as _, Ptr, Text as _};

/// Lock-free cache-friendly sampling circular queue for large
/// records. Intended for fast transfer of large records between a
/// single producer and a single consumer. If the queue is full,
/// start_enqueue will return nullptr. The queue is designed with
/// a goal in mind to evade cache lines thrashing by preventing
/// simultaneous reads and writes to adjanced memory locations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue246 {
    pub buffer: [SamplingCircularQueueEntry<TickSampleEventRecord, 246>; 246],
    pub enqueue_pos: Ptr<SamplingCircularQueueEntry<TickSampleEventRecord, 246>>,
    pub pad_535304: [u8; 56],
    pub dequeue_pos: Ptr<SamplingCircularQueueEntry<TickSampleEventRecord, 246>>,
}

/// Reserved values for the entry marker.
pub type SamplingCircularQueueEnum = u32;
/// Marks clean (processed) entries.
pub const EMPTY: SamplingCircularQueueEnum = 0;
/// Marks entries already filled by the producer but not yet
/// completely processed by the consumer.
pub const FULL: SamplingCircularQueueEnum = 1;

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueueEntry<T, const LENGTH: u32> {
    pub record: T,
    pub marker: i32,
}

impl<const LENGTH: u32> SamplingCircularQueueEntry<isize, LENGTH> {
    #[inline]
    pub unsafe fn new() -> Self { Self { record: 0, marker: EMPTY as i32 } }
}

impl SamplingCircularQueueEntry<TickSampleEventRecord, 246> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.record.construct();
        self.m().marker = EMPTY as i32;
    }
}

impl SamplingCircularQueue246 {
    // Include the non-inl header before the rest of the headers.

    /// Executed on the application thread.
    pub unsafe fn construct(&self) {
        rt::construct_array(
            self.buffer.p().cast::<SamplingCircularQueueEntry<TickSampleEventRecord, 246>>(),
            rt::len(self.buffer.p()),
            |e_1| e_1.construct(),
        );
        self.m().enqueue_pos = self.buffer.p().cast();
        self.m().dequeue_pos = self.buffer.p().cast();
    }

    /// Executed on the consumer (analyzer) thread.
    /// Retrieves, but does not remove, the head of this queue, returning nullptr
    /// if this queue is empty. After the record had been read by a consumer,
    /// Remove must be called.
    pub unsafe fn peek(&self) -> Ptr<TickSampleEventRecord> {
        seq_cst_memory_fence();
        if acquire_load_i32(self.dequeue_pos.marker.p().raw()) == FULL as i32 {
            return self.dequeue_pos.record.p();
        }
        Ptr::null()
    }

    pub unsafe fn remove(&self) {
        release_store_i32(self.dequeue_pos.marker.p().raw(), EMPTY as i32);
        self.m().dequeue_pos = self.next(self.dequeue_pos);
    }

    /// start_enqueue returns a pointer to a memory location for storing the next
    /// record or nullptr if all entries are full at the moment.
    pub unsafe fn start_enqueue(&self) -> Ptr<TickSampleEventRecord> {
        seq_cst_memory_fence();
        if acquire_load_i32(self.enqueue_pos.marker.p().raw()) == EMPTY as i32 {
            return self.enqueue_pos.record.p();
        }
        Ptr::null()
    }

    /// Notifies the queue that the producer has complete writing data into the
    /// memory returned by start_enqueue and it can be passed to the consumer.
    pub unsafe fn finish_enqueue(&self) {
        release_store_i32(self.enqueue_pos.marker.p().raw(), FULL as i32);
        self.m().enqueue_pos = self.next(self.enqueue_pos);
    }

    pub unsafe fn next(
        &self,
        entry: Ptr<SamplingCircularQueueEntry<TickSampleEventRecord, 246>>,
    ) -> Ptr<SamplingCircularQueueEntry<TickSampleEventRecord, 246>> {
        let next = entry.add(1);
        if next == self.buffer.p().cast::<SamplingCircularQueueEntry<TickSampleEventRecord, 246>>().add(246) {
            return self.buffer.p().cast();
        }
        next
    }
}
