// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/circular-queue-inl.h, src/profiler/circular-queue.h

use crate::src::base::atomicops::{Acquire_Load_i32, Release_Store_i32, SeqCst_MemoryFence};

impl SamplingCircularQueue_isize_12 {
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_12_Entry, 12usize, |e_1| {
            *e_1 = SamplingCircularQueue_isize_12_Entry::new()
        });
        (*this).enqueue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_12_Entry;
        (*this).dequeue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_12_Entry;
    }
}

impl SamplingCircularQueue_isize_4 {
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_4_Entry, 4usize, |e_1| {
            *e_1 = SamplingCircularQueue_isize_4_Entry::new()
        });
        (*this).enqueue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_4_Entry;
        (*this).dequeue_pos_ = &raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_4_Entry;
    }
}

impl SamplingCircularQueue_isize_12 {
    pub unsafe fn Peek(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).dequeue_pos_).marker) == Self::kFull as i32 {
            return &raw mut (*(*this).dequeue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }
}

impl SamplingCircularQueue_isize_4 {
    pub unsafe fn Peek(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).dequeue_pos_).marker) == Self::kFull as i32 {
            return &raw mut (*(*this).dequeue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }
}

impl SamplingCircularQueue_isize_12 {
    pub unsafe fn Remove(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).dequeue_pos_).marker, Self::kEmpty as i32);
        (*this).dequeue_pos_ = Self::Next(this, (*this).dequeue_pos_);
    }
}

impl SamplingCircularQueue_isize_4 {
    pub unsafe fn Remove(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).dequeue_pos_).marker, Self::kEmpty as i32);
        (*this).dequeue_pos_ = Self::Next(this, (*this).dequeue_pos_);
    }
}

impl SamplingCircularQueue_isize_12 {
    pub unsafe fn StartEnqueue(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).enqueue_pos_).marker) == Self::kEmpty as i32 {
            return &raw mut (*(*this).enqueue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }
}

impl SamplingCircularQueue_isize_4 {
    pub unsafe fn StartEnqueue(this: *mut Self) -> *mut isize {
        SeqCst_MemoryFence();
        if Acquire_Load_i32(&raw const (*(*this).enqueue_pos_).marker) == Self::kEmpty as i32 {
            return &raw mut (*(*this).enqueue_pos_).record;
        }
        std::ptr::null_mut::<isize>()
    }
}

impl SamplingCircularQueue_isize_12 {
    pub unsafe fn FinishEnqueue(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).enqueue_pos_).marker, Self::kFull as i32);
        (*this).enqueue_pos_ = Self::Next(this, (*this).enqueue_pos_);
    }
}

impl SamplingCircularQueue_isize_4 {
    pub unsafe fn FinishEnqueue(this: *mut Self) {
        Release_Store_i32(&raw mut (*(*this).enqueue_pos_).marker, Self::kFull as i32);
        (*this).enqueue_pos_ = Self::Next(this, (*this).enqueue_pos_);
    }
}

impl SamplingCircularQueue_isize_12 {
    pub unsafe fn Next(
        this: *mut Self,
        entry: *mut SamplingCircularQueue_isize_12_Entry,
    ) -> *mut SamplingCircularQueue_isize_12_Entry {
        let next: *mut SamplingCircularQueue_isize_12_Entry = entry.add(1);
        if next == (&raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_12_Entry).add(12) {
            return &raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_12_Entry;
        }
        next
    }
}

impl SamplingCircularQueue_isize_4 {
    pub unsafe fn Next(
        this: *mut Self,
        entry: *mut SamplingCircularQueue_isize_4_Entry,
    ) -> *mut SamplingCircularQueue_isize_4_Entry {
        let next: *mut SamplingCircularQueue_isize_4_Entry = entry.add(1);
        if next == (&raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_4_Entry).add(4) {
            return &raw mut (*this).buffer_ as *mut SamplingCircularQueue_isize_4_Entry;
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
pub struct SamplingCircularQueue_isize_12 {
    pub buffer_: [SamplingCircularQueue_isize_12_Entry; 12],
    pub enqueue_pos_: *mut SamplingCircularQueue_isize_12_Entry,
    pub pad_776: [u8; 56],
    pub dequeue_pos_: *mut SamplingCircularQueue_isize_12_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_isize_4 {
    pub buffer_: [SamplingCircularQueue_isize_4_Entry; 4],
    pub enqueue_pos_: *mut SamplingCircularQueue_isize_4_Entry,
    pub pad_264: [u8; 56],
    pub dequeue_pos_: *mut SamplingCircularQueue_isize_4_Entry,
}

// Reserved values for the entry marker.
pub type SamplingCircularQueue_isize_12_Enum = u32;
impl SamplingCircularQueue_isize_12 {
    pub const kEmpty: SamplingCircularQueue_isize_12_Enum = 0;
    pub const kFull: SamplingCircularQueue_isize_12_Enum = 1;
}

pub type SamplingCircularQueue_isize_4_Enum = u32;
impl SamplingCircularQueue_isize_4 {
    pub const kEmpty: SamplingCircularQueue_isize_4_Enum = 0;
    pub const kFull: SamplingCircularQueue_isize_4_Enum = 1;
}

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_isize_12_Entry {
    pub record: isize,
    pub marker: i32,
}

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct SamplingCircularQueue_isize_4_Entry {
    pub record: isize,
    pub marker: i32,
}

impl SamplingCircularQueue_isize_12_Entry {
    #[inline]
    pub unsafe fn new() -> Self { Self { record: 0, marker: SamplingCircularQueue_isize_12::kEmpty as i32 } }
}

impl SamplingCircularQueue_isize_4_Entry {
    #[inline]
    pub unsafe fn new() -> Self { Self { record: 0, marker: SamplingCircularQueue_isize_4::kEmpty as i32 } }
}
