// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::uninitialized_algorithms::__Cr_uninitialized_move_T_T_T_263_ec7d7;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::heap::heap::StrongRootAllocator_usize;

/// A dynamically growing FIFO circular queue backed by an `Allocator`-allocated
/// buffer and two pointers (`head_` and `tail_`).
///
/// Invariants:
/// - When empty: `head_ == nullptr` (`tail_` is `nullptr` if unallocated, or in
///   `[buffer_, buffer_end_)` if allocated).
/// - When non-empty: `head_` points to the next element to be dequeued, and
///   `tail_` points to the next slot to be written on enqueue.
/// - When full (or unallocated): `head_ == tail_`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_GrowingCircularQueue_213cd<T> {
    pub buffer_: *mut T,
    pub buffer_end_: *mut T,
    pub head_: *mut T,
    pub tail_: *mut T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_GrowingCircularQueue_a8fd5<T, Allocator> {
    pub allocator_: Allocator,
    pub buffer_: *mut T,
    pub buffer_end_: *mut T,
    pub head_: *mut T,
    pub tail_: *mut T,
}

pub const kInitialCapacity: usize = 4;

impl<T: Copy> base_GrowingCircularQueue_213cd<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            buffer_: std::ptr::null_mut::<T>(),
            buffer_end_: std::ptr::null_mut::<T>(),
            head_: std::ptr::null_mut::<T>(),
            tail_: std::ptr::null_mut::<T>(),
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).head_.is_null() }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::empty(this) {
            return 0;
        }
        if (*this).tail_ > (*this).head_ {
            return rt::ptr_diff((*this).tail_, (*this).head_) as usize;
        }
        Self::capacity(this).wrapping_sub(rt::ptr_diff((*this).head_, (*this).tail_) as usize)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end_, (*this).buffer_) as usize }
}

impl<T: Copy, Allocator: Copy> base_GrowingCircularQueue_a8fd5<T, Allocator> {
    #[inline]
    pub unsafe fn new(allocator: Allocator) -> Self {
        Self {
            allocator_: allocator,
            buffer_: std::ptr::null_mut::<T>(),
            buffer_end_: std::ptr::null_mut::<T>(),
            head_: std::ptr::null_mut::<T>(),
            tail_: std::ptr::null_mut::<T>(),
        }
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end_, (*this).buffer_) as usize }

    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> T {
        let result = *(*this).head_;
        (*this).head_ = (*this).head_.add(1);
        if (*this).head_ == (*this).buffer_end_ {
            (*this).head_ = (*this).buffer_;
        }
        if (*this).head_ == (*this).tail_ {
            (*this).head_ = std::ptr::null_mut::<T>();
        }
        result
    }

    #[inline(always)]
    pub unsafe fn EnqueueUnchecked(this: *mut Self, value: T) {
        if (*this).head_.is_null() {
            (*this).head_ = (*this).tail_;
        }
        __Cr_construct_at_T_T_35_d9053::<T>((*this).tail_, value);
        (*this).tail_ = (*this).tail_.add(1);
        if (*this).tail_ == (*this).buffer_end_ {
            (*this).tail_ = (*this).buffer_;
        }
    }
}

impl base_GrowingCircularQueue_a8fd5<usize, StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn base_dtor_d939c(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::base_FreeStorage_f2531(this);
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).head_.is_null() }

    #[inline]
    pub unsafe fn Enqueue_usize(this: *mut Self, value: usize) {
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue_usize(this, value);
            return;
        }
        Self::EnqueueUnchecked(this, value);
    }

    #[inline(never)]
    pub unsafe fn GrowAndEnqueue_usize(this: *mut Self, value: usize) {
        Self::base_Grow_55589(this);
        Self::EnqueueUnchecked(this, value);
    }

    #[inline]
    pub unsafe fn base_Grow_55589(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ = StrongRootAllocator_usize::allocate(&raw mut (*this).allocator_, kInitialCapacity);
            (*this).buffer_end_ = (*this).buffer_.add(kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = StrongRootAllocator_usize::allocate(&raw mut (*this).allocator_, new_capacity);
        let mid = __Cr_uninitialized_move_T_T_T_263_ec7d7::<usize>((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = __Cr_uninitialized_move_T_T_T_263_ec7d7::<usize>((*this).buffer_, (*this).head_, mid);
        StrongRootAllocator_usize::deallocate(&raw mut (*this).allocator_, (*this).buffer_, old_capacity);
        (*this).buffer_ = new_buffer;
        (*this).buffer_end_ = new_buffer.add(new_capacity);
        (*this).head_ = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorage_f2531(this: *mut Self) {
        StrongRootAllocator_usize::deallocate(&raw mut (*this).allocator_, (*this).buffer_, Self::capacity(this));
    }
}
