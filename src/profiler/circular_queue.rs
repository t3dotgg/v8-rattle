// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/circular-queue-inl.h, src/profiler/circular-queue.h

use crate::src::base::atomicops::{Acquire_Load_i32, Release_Store_i32, SeqCst_MemoryFence};
use crate::src::profiler::cpu_profiler::TickSampleEventRecord;

impl SamplingCircularQueue_TickSampleEventRecord_246 {
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).buffer_ as *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry,
            246usize,
            |e_1| SamplingCircularQueue_TickSampleEventRecord_246_Entry::ctor(e_1),
        );
        (*this).enqueue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry;
        (*this).dequeue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry;
    }

    pub unsafe fn Peek(this: *mut Self) -> *mut TickSampleEventRecord {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).dequeue_pos_).marker) == Self::kFull as i32 {
            return &raw mut (*(*this).dequeue_pos_).record;
        }
        std::ptr::null_mut::<TickSampleEventRecord>()
    }

    pub unsafe fn Remove(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).dequeue_pos_).marker, Self::kEmpty as i32);
        (*this).dequeue_pos_ = Self::Next(this, (*this).dequeue_pos_);
    }

    pub unsafe fn StartEnqueue(this: *mut Self) -> *mut TickSampleEventRecord {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).enqueue_pos_).marker) == Self::kEmpty as i32 {
            return &raw mut (*(*this).enqueue_pos_).record;
        }
        std::ptr::null_mut::<TickSampleEventRecord>()
    }

    pub unsafe fn FinishEnqueue(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).enqueue_pos_).marker, Self::kFull as i32);
        (*this).enqueue_pos_ = Self::Next(this, (*this).enqueue_pos_);
    }

    pub unsafe fn Next(
        this: *mut Self,
        entry: *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry,
    ) -> *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry {
        let next: *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry = entry.add(1);
        if next == (&raw mut (*this).buffer_ as *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry).add(246) {
            return &raw mut (*this).buffer_ as *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry;
        }
        next
    }
}

// Lock-free cache-friendly sampling circular queue for large
// records. Intended for fast transfer of large records between a
// single producer and a single consumer. If the queue is full,
// StartEnqueue will return nullptr. The queue is designed with
// a goal in mind to evade cache lines thrashing by preventing
// simultaneous reads and writes to adjanced memory locations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_TickSampleEventRecord_246 {
    pub buffer_: [SamplingCircularQueue_TickSampleEventRecord_246_Entry; 246],
    pub enqueue_pos_: *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry,
    pub pad_535304: [u8; 56],
    pub dequeue_pos_: *mut SamplingCircularQueue_TickSampleEventRecord_246_Entry,
}

// Reserved values for the entry marker.
pub type SamplingCircularQueue_TickSampleEventRecord_246_Enum = u32;
impl SamplingCircularQueue_TickSampleEventRecord_246 {
    pub const kEmpty: SamplingCircularQueue_TickSampleEventRecord_246_Enum = 0;
    pub const kFull: SamplingCircularQueue_TickSampleEventRecord_246_Enum = 1;
}

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_TickSampleEventRecord_246_Entry {
    pub record: TickSampleEventRecord,
    pub marker: i32,
}

impl SamplingCircularQueue_TickSampleEventRecord_246_Entry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TickSampleEventRecord::ctor(&raw mut (*this).record);
        (*this).marker = SamplingCircularQueue_TickSampleEventRecord_246::kEmpty as i32;
    }
}
