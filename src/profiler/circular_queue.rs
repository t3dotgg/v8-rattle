// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/circular-queue-inl.h, src/profiler/circular-queue.h

use crate::src::base::atomicops::{acquire_load_i32, release_store_i32, seq_cst_memory_fence};
use crate::src::profiler::cpu_profiler::TickSampleEventRecord;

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
    pub enqueue_pos: *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>,
    pub pad_535304: [u8; 56],
    pub dequeue_pos: *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>,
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
    pub unsafe fn construct(this: *mut Self) {
        TickSampleEventRecord::construct(&raw mut (*this).record);
        (*this).marker = EMPTY as i32;
    }
}

impl SamplingCircularQueue246 {
    // Include the non-inl header before the rest of the headers.

    /// Executed on the application thread.
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>,
            rt::len(&raw const (*this).buffer),
            |e_1| SamplingCircularQueueEntry::<TickSampleEventRecord, 246>::construct(e_1),
        );
        (*this).enqueue_pos = &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>;
        (*this).dequeue_pos = &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>;
    }

    /// Executed on the consumer (analyzer) thread.
    /// Retrieves, but does not remove, the head of this queue, returning nullptr
    /// if this queue is empty. After the record had been read by a consumer,
    /// Remove must be called.
    pub unsafe fn peek(this: *mut Self) -> *mut TickSampleEventRecord {
        seq_cst_memory_fence();
        if acquire_load_i32(&raw const (*(*this).dequeue_pos).marker) == FULL as i32 {
            return &raw mut (*(*this).dequeue_pos).record;
        }
        std::ptr::null_mut::<TickSampleEventRecord>()
    }

    pub unsafe fn remove(this: *mut Self) {
        release_store_i32(&raw mut (*(*this).dequeue_pos).marker, EMPTY as i32);
        (*this).dequeue_pos = Self::next(this, (*this).dequeue_pos);
    }

    /// start_enqueue returns a pointer to a memory location for storing the next
    /// record or nullptr if all entries are full at the moment.
    pub unsafe fn start_enqueue(this: *mut Self) -> *mut TickSampleEventRecord {
        seq_cst_memory_fence();
        if acquire_load_i32(&raw const (*(*this).enqueue_pos).marker) == EMPTY as i32 {
            return &raw mut (*(*this).enqueue_pos).record;
        }
        std::ptr::null_mut::<TickSampleEventRecord>()
    }

    /// Notifies the queue that the producer has complete writing data into the
    /// memory returned by start_enqueue and it can be passed to the consumer.
    pub unsafe fn finish_enqueue(this: *mut Self) {
        release_store_i32(&raw mut (*(*this).enqueue_pos).marker, FULL as i32);
        (*this).enqueue_pos = Self::next(this, (*this).enqueue_pos);
    }

    pub unsafe fn next(
        this: *mut Self,
        entry: *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>,
    ) -> *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246> {
        let next = entry.add(1);
        if next == (&raw mut (*this).buffer as *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>).add(246) {
            return &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<TickSampleEventRecord, 246>;
        }
        next
    }
}
