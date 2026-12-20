// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/circular-queue-inl.h, src/profiler/circular-queue.h

use crate::src::base::atomicops::{acquire_load_i32, release_store_i32, seq_cst_memory_fence};
use crate::src::profiler::circular_queue::{EMPTY, FULL, SamplingCircularQueueEntry};

/// Lock-free cache-friendly sampling circular queue for large
/// records. Intended for fast transfer of large records between a
/// single producer and a single consumer. If the queue is full,
/// start_enqueue will return nullptr. The queue is designed with
/// a goal in mind to evade cache lines thrashing by preventing
/// simultaneous reads and writes to adjanced memory locations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue12 {
    pub buffer: [SamplingCircularQueueEntry<isize, 12>; 12],
    pub enqueue_pos: *mut SamplingCircularQueueEntry<isize, 12>,
    pub pad_776: [u8; 56],
    pub dequeue_pos: *mut SamplingCircularQueueEntry<isize, 12>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue4 {
    pub buffer: [SamplingCircularQueueEntry<isize, 4>; 4],
    pub enqueue_pos: *mut SamplingCircularQueueEntry<isize, 4>,
    pub pad_264: [u8; 56],
    pub dequeue_pos: *mut SamplingCircularQueueEntry<isize, 4>,
}

impl SamplingCircularQueue12 {
    // Include the non-inl header before the rest of the headers.

    /// Executed on the application thread.
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 12>,
            rt::len(&raw const (*this).buffer),
            |e_1| *e_1 = SamplingCircularQueueEntry::<isize, 12>::new(),
        );
        (*this).enqueue_pos = &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 12>;
        (*this).dequeue_pos = &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 12>;
    }

    /// Executed on the consumer (analyzer) thread.
    /// Retrieves, but does not remove, the head of this queue, returning nullptr
    /// if this queue is empty. After the record had been read by a consumer,
    /// Remove must be called.
    pub unsafe fn peek(this: *mut Self) -> *mut isize {
        seq_cst_memory_fence();
        if acquire_load_i32(&raw const (*(*this).dequeue_pos).marker) == FULL as i32 {
            return &raw mut (*(*this).dequeue_pos).record;
        }
        std::ptr::null_mut::<isize>()
    }

    pub unsafe fn remove(this: *mut Self) {
        release_store_i32(&raw mut (*(*this).dequeue_pos).marker, EMPTY as i32);
        (*this).dequeue_pos = Self::next(this, (*this).dequeue_pos);
    }

    /// start_enqueue returns a pointer to a memory location for storing the next
    /// record or nullptr if all entries are full at the moment.
    pub unsafe fn start_enqueue(this: *mut Self) -> *mut isize {
        seq_cst_memory_fence();
        if acquire_load_i32(&raw const (*(*this).enqueue_pos).marker) == EMPTY as i32 {
            return &raw mut (*(*this).enqueue_pos).record;
        }
        std::ptr::null_mut::<isize>()
    }

    /// Notifies the queue that the producer has complete writing data into the
    /// memory returned by start_enqueue and it can be passed to the consumer.
    pub unsafe fn finish_enqueue(this: *mut Self) {
        release_store_i32(&raw mut (*(*this).enqueue_pos).marker, FULL as i32);
        (*this).enqueue_pos = Self::next(this, (*this).enqueue_pos);
    }

    pub unsafe fn next(
        this: *mut Self,
        entry: *mut SamplingCircularQueueEntry<isize, 12>,
    ) -> *mut SamplingCircularQueueEntry<isize, 12> {
        let next = entry.add(1);
        if next == (&raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 12>).add(12) {
            return &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 12>;
        }
        next
    }
}

impl SamplingCircularQueue4 {
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 4>,
            rt::len(&raw const (*this).buffer),
            |e_1| *e_1 = SamplingCircularQueueEntry::<isize, 4>::new(),
        );
        (*this).enqueue_pos = &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 4>;
        (*this).dequeue_pos = &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 4>;
    }

    pub unsafe fn peek(this: *mut Self) -> *mut isize {
        seq_cst_memory_fence();
        if acquire_load_i32(&raw const (*(*this).dequeue_pos).marker) == FULL as i32 {
            return &raw mut (*(*this).dequeue_pos).record;
        }
        std::ptr::null_mut::<isize>()
    }

    pub unsafe fn remove(this: *mut Self) {
        release_store_i32(&raw mut (*(*this).dequeue_pos).marker, EMPTY as i32);
        (*this).dequeue_pos = Self::next(this, (*this).dequeue_pos);
    }

    pub unsafe fn start_enqueue(this: *mut Self) -> *mut isize {
        seq_cst_memory_fence();
        if acquire_load_i32(&raw const (*(*this).enqueue_pos).marker) == EMPTY as i32 {
            return &raw mut (*(*this).enqueue_pos).record;
        }
        std::ptr::null_mut::<isize>()
    }

    pub unsafe fn finish_enqueue(this: *mut Self) {
        release_store_i32(&raw mut (*(*this).enqueue_pos).marker, FULL as i32);
        (*this).enqueue_pos = Self::next(this, (*this).enqueue_pos);
    }

    pub unsafe fn next(
        this: *mut Self,
        entry: *mut SamplingCircularQueueEntry<isize, 4>,
    ) -> *mut SamplingCircularQueueEntry<isize, 4> {
        let next = entry.add(1);
        if next == (&raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 4>).add(4) {
            return &raw mut (*this).buffer as *mut SamplingCircularQueueEntry<isize, 4>;
        }
        next
    }
}
