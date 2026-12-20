// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::__memory::uninitialized_algorithms::uninitialized_move_usize_ptr_usize_ptr;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::copies::lib::__memory::construct_at::construct_at_usize_usize_usize_ptr;
use crate::src::heap::heap::StrongRootAllocator_usize;

// A dynamically growing FIFO circular queue backed by an `Allocator`-allocated
// buffer and two pointers (`head_` and `tail_`).
//
// Invariants:
// - When empty: `head_ == nullptr` (`tail_` is `nullptr` if unallocated, or in
//   `[buffer_, buffer_end_)` if allocated).
// - When non-empty: `head_` points to the next element to be dequeued, and
//   `tail_` points to the next slot to be written on enqueue.
// - When full (or unallocated): `head_ == tail_`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueue_usize_StrongRootAllocator_usize {
    pub allocator_: StrongRootAllocator_usize,
    pub buffer_: *mut usize,
    pub buffer_end_: *mut usize,
    pub head_: *mut usize,
    pub tail_: *mut usize,
}

impl GrowingCircularQueue_usize_StrongRootAllocator_usize {
    pub const kInitialCapacity: usize = 4;

    #[inline]
    pub unsafe fn new(allocator: StrongRootAllocator_usize) -> Self {
        Self {
            allocator_: allocator,
            buffer_: std::ptr::null_mut::<usize>(),
            buffer_end_: std::ptr::null_mut::<usize>(),
            head_: std::ptr::null_mut::<usize>(),
            tail_: std::ptr::null_mut::<usize>(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::FreeStorage(this);
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).head_.is_null() }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end_, (*this).buffer_) as usize }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, value: usize) {
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue(this, value);
            return;
        }
        Self::EnqueueUnchecked(this, value);
    }

    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> usize {
        let result = *(*this).head_;
        (*this).head_ = (*this).head_.add(1);
        if (*this).head_ == (*this).buffer_end_ {
            (*this).head_ = (*this).buffer_;
        }
        if (*this).head_ == (*this).tail_ {
            (*this).head_ = std::ptr::null_mut::<usize>();
        }
        result
    }

    #[inline(always)]
    pub unsafe fn EnqueueUnchecked(this: *mut Self, value: usize) {
        if (*this).head_.is_null() {
            (*this).head_ = (*this).tail_;
        }
        construct_at_usize_usize_usize_ptr((*this).tail_, value);
        (*this).tail_ = (*this).tail_.add(1);
        if (*this).tail_ == (*this).buffer_end_ {
            (*this).tail_ = (*this).buffer_;
        }
    }

    #[inline(never)]
    pub unsafe fn GrowAndEnqueue(this: *mut Self, value: usize) {
        Self::Grow(this);
        Self::EnqueueUnchecked(this, value);
    }

    #[inline]
    pub unsafe fn Grow(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ = StrongRootAllocator_usize::allocate(&raw mut (*this).allocator_, Self::kInitialCapacity);
            (*this).buffer_end_ = (*this).buffer_.add(Self::kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = StrongRootAllocator_usize::allocate(&raw mut (*this).allocator_, new_capacity);
        let mid = uninitialized_move_usize_ptr_usize_ptr((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = uninitialized_move_usize_ptr_usize_ptr((*this).buffer_, (*this).head_, mid);
        StrongRootAllocator_usize::deallocate(&raw mut (*this).allocator_, (*this).buffer_, old_capacity);
        (*this).buffer_ = new_buffer;
        (*this).buffer_end_ = new_buffer.add(new_capacity);
        (*this).head_ = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        StrongRootAllocator_usize::deallocate(&raw mut (*this).allocator_, (*this).buffer_, Self::capacity(this));
    }
}
