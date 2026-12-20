// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/circular-queue-inl.h, src/profiler/circular-queue.h

use crate::src::base::atomicops::{Acquire_Load_i32, Release_Store_i32, SeqCst_MemoryFence};
use crate::src::profiler::circular_queue::{SamplingCircularQueue_Entry, kEmpty, kFull};

impl SamplingCircularQueue_isize_12 {
    // Include the non-inl header before the rest of the headers.

    /// Executed on the application thread.
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 12>,
            rt::len(&raw const (*this).buffer_),
            |e_1| *e_1 = SamplingCircularQueue_Entry::<isize, 12>::new(),
        );
        (*this).enqueue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 12>;
        (*this).dequeue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 12>;
    }

    /// Executed on the consumer (analyzer) thread.
    /// Retrieves, but does not remove, the head of this queue, returning nullptr
    /// if this queue is empty. After the record had been read by a consumer,
    /// Remove must be called.
    pub unsafe fn Peek(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).dequeue_pos_).marker) == kFull as i32 {
            return &raw mut (*(*this).dequeue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }

    pub unsafe fn Remove(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).dequeue_pos_).marker, kEmpty as i32);
        (*this).dequeue_pos_ = Self::Next(this, (*this).dequeue_pos_);
    }

    /// StartEnqueue returns a pointer to a memory location for storing the next
    /// record or nullptr if all entries are full at the moment.
    pub unsafe fn StartEnqueue(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).enqueue_pos_).marker) == kEmpty as i32 {
            return &raw mut (*(*this).enqueue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }

    /// Notifies the queue that the producer has complete writing data into the
    /// memory returned by StartEnqueue and it can be passed to the consumer.
    pub unsafe fn FinishEnqueue(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).enqueue_pos_).marker, kFull as i32);
        (*this).enqueue_pos_ = Self::Next(this, (*this).enqueue_pos_);
    }

    pub unsafe fn Next(
        this: *mut Self,
        entry: *mut SamplingCircularQueue_Entry<isize, 12>,
    ) -> *mut SamplingCircularQueue_Entry<isize, 12> {
        let next = entry.add(1);
        if next == (&raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 12>).add(12) {
            return &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 12>;
        }
        next
    }
}

impl SamplingCircularQueue_isize_4 {
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 4>,
            rt::len(&raw const (*this).buffer_),
            |e_1| *e_1 = SamplingCircularQueue_Entry::<isize, 4>::new(),
        );
        (*this).enqueue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 4>;
        (*this).dequeue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 4>;
    }

    pub unsafe fn Peek(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).dequeue_pos_).marker) == kFull as i32 {
            return &raw mut (*(*this).dequeue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }

    pub unsafe fn Remove(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).dequeue_pos_).marker, kEmpty as i32);
        (*this).dequeue_pos_ = Self::Next(this, (*this).dequeue_pos_);
    }

    pub unsafe fn StartEnqueue(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).enqueue_pos_).marker) == kEmpty as i32 {
            return &raw mut (*(*this).enqueue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }

    pub unsafe fn FinishEnqueue(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).enqueue_pos_).marker, kFull as i32);
        (*this).enqueue_pos_ = Self::Next(this, (*this).enqueue_pos_);
    }

    pub unsafe fn Next(
        this: *mut Self,
        entry: *mut SamplingCircularQueue_Entry<isize, 4>,
    ) -> *mut SamplingCircularQueue_Entry<isize, 4> {
        let next = entry.add(1);
        if next == (&raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 4>).add(4) {
            return &raw mut (*this).buffer_ as *mut SamplingCircularQueue_Entry<isize, 4>;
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
pub struct SamplingCircularQueue_isize_12 {
    pub buffer_: [SamplingCircularQueue_Entry<isize, 12>; 12],
    pub enqueue_pos_: *mut SamplingCircularQueue_Entry<isize, 12>,
    pub pad_776: [u8; 56],
    pub dequeue_pos_: *mut SamplingCircularQueue_Entry<isize, 12>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_isize_4 {
    pub buffer_: [SamplingCircularQueue_Entry<isize, 4>; 4],
    pub enqueue_pos_: *mut SamplingCircularQueue_Entry<isize, 4>,
    pub pad_264: [u8; 56],
    pub dequeue_pos_: *mut SamplingCircularQueue_Entry<isize, 4>,
}
