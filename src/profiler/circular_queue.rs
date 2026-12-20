// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/circular-queue-inl.h, src/profiler/circular-queue.h

use crate::src::base::atomicops::{Acquire_Load_i32, Release_Store_i32, SeqCst_MemoryFence};
use crate::src::profiler::cpu_profiler::TickSampleEventRecord;

impl SamplingCircularQueue_TickSampleEventRecord_246 {
    // Include the non-inl header before the rest of the headers.

    /// Executed on the application thread.
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>,
            rt::len(&raw const (*this).buffer_),
            |e_1| SamplingCircularQueue_Entry::<TickSampleEventRecord, 246>::ctor(e_1),
        );
        (*this).enqueue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>;
        (*this).dequeue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>;
    }

    /// Executed on the consumer (analyzer) thread.
    /// Retrieves, but does not remove, the head of this queue, returning nullptr
    /// if this queue is empty. After the record had been read by a consumer,
    /// Remove must be called.
    pub unsafe fn Peek(this: *mut Self) -> *mut TickSampleEventRecord {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).dequeue_pos_).marker) == kFull as i32 {
            return &raw mut (*(*this).dequeue_pos_).record;
        }
        std::ptr::null_mut::<TickSampleEventRecord>()
    }

    pub unsafe fn Remove(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).dequeue_pos_).marker, kEmpty as i32);
        (*this).dequeue_pos_ = Self::Next(this, (*this).dequeue_pos_);
    }

    /// StartEnqueue returns a pointer to a memory location for storing the next
    /// record or nullptr if all entries are full at the moment.
    pub unsafe fn StartEnqueue(this: *mut Self) -> *mut TickSampleEventRecord {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).enqueue_pos_).marker) == kEmpty as i32 {
            return &raw mut (*(*this).enqueue_pos_).record;
        }
        std::ptr::null_mut::<TickSampleEventRecord>()
    }

    /// Notifies the queue that the producer has complete writing data into the
    /// memory returned by StartEnqueue and it can be passed to the consumer.
    pub unsafe fn FinishEnqueue(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).enqueue_pos_).marker, kFull as i32);
        (*this).enqueue_pos_ = Self::Next(this, (*this).enqueue_pos_);
    }

    pub unsafe fn Next(
        this: *mut Self,
        entry: *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>,
    ) -> *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246> {
        let next = entry.add(1);
        if next == (&raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>).add(246) {
            return &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>;
        }
        next
    }
}

/// Lock-free cache-friendly sampling circular queue for large
/// records. Intended for fast transfer of large records between a
/// single producer and a single consumer. If the queue is full,
/// StartEnqueue will return nullptr. The queue is designed with
/// a goal in mind to evade cache lines thrashing by preventing
/// simultaneous reads and writes to adjanced memory locations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_TickSampleEventRecord_246 {
    pub buffer_: [SamplingCircularQueue_Entry<TickSampleEventRecord, 246>; 246],
    pub enqueue_pos_: *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>,
    pub pad_535304: [u8; 56],
    pub dequeue_pos_: *mut SamplingCircularQueue_Entry<TickSampleEventRecord, 246>,
}

/// Reserved values for the entry marker.
pub type SamplingCircularQueue_Enum = u32;
/// Marks clean (processed) entries.
pub const kEmpty: SamplingCircularQueue_Enum = 0;
/// Marks entries already filled by the producer but not yet
/// completely processed by the consumer.
pub const kFull: SamplingCircularQueue_Enum = 1;

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_Entry<T, const Length: u32> {
    pub record: T,
    pub marker: i32,
}

impl<const Length: u32> SamplingCircularQueue_Entry<isize, Length> {
    #[inline]
    pub unsafe fn new() -> Self { Self { record: 0, marker: kEmpty as i32 } }
}

impl SamplingCircularQueue_Entry<TickSampleEventRecord, 246> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TickSampleEventRecord::ctor(&raw mut (*this).record);
        (*this).marker = kEmpty as i32;
    }
}
