// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::__memory::uninitialized_algorithms::uninitialized_move_i32_ptr_i32_ptr;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::copies::lib::__memory::allocator::allocator_i32;
use crate::src::copies::lib::__memory::construct_at::construct_at_i32_i32_i32_ptr;
use crate::test_::unittests::base::growing_circular_queue_unittest::CountingAllocator_i32;
use crate::test_::unittests::copies::lib::__memory::allocator::allocator_unique_ptr_i32;
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    construct_at_unique_ptr_i32_f448, destroy_at_unique_ptr_i32,
};
use crate::test_::unittests::copies::lib::__memory::destroy::destroy_unique_ptr_i32_ptr;
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::uninitialized_move_b6d6;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_i32;
use crate::test_::unittests::copies::lib::__utility::exchange::exchange_unique_ptr_i32_ptr_mutrtcvoid;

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
pub struct GrowingCircularQueue_i32 {
    pub buffer_: *mut i32,
    pub buffer_end_: *mut i32,
    pub head_: *mut i32,
    pub tail_: *mut i32,
}

impl rt::Destroy for GrowingCircularQueue_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowingCircularQueue_i32) { GrowingCircularQueue_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueue_i32_CountingAllocator_i32 {
    pub allocator_: CountingAllocator_i32,
    pub buffer_: *mut i32,
    pub buffer_end_: *mut i32,
    pub head_: *mut i32,
    pub tail_: *mut i32,
}

impl rt::Destroy for GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowingCircularQueue_i32_CountingAllocator_i32) {
        GrowingCircularQueue_i32_CountingAllocator_i32::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueue_unique_ptr_i32 {
    pub buffer_: *mut unique_ptr_i32,
    pub buffer_end_: *mut unique_ptr_i32,
    pub head_: *mut unique_ptr_i32,
    pub tail_: *mut unique_ptr_i32,
}

impl rt::Destroy for GrowingCircularQueue_unique_ptr_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowingCircularQueue_unique_ptr_i32) {
        GrowingCircularQueue_unique_ptr_i32::dtor(this)
    }
}

impl GrowingCircularQueue_i32 {
    pub const kInitialCapacity: usize = 4;
}

pub static GrowingCircularQueue_i32_kInitialCapacity_: rt::Const<usize> =
    rt::Const::new(GrowingCircularQueue_i32::kInitialCapacity);

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    pub const kInitialCapacity: usize = 4;
}

impl GrowingCircularQueue_unique_ptr_i32 {
    pub const kInitialCapacity: usize = 4;
}

impl GrowingCircularQueue_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            buffer_: std::ptr::null_mut::<i32>(),
            buffer_end_: std::ptr::null_mut::<i32>(),
            head_: std::ptr::null_mut::<i32>(),
            tail_: std::ptr::null_mut::<i32>(),
        }
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            buffer_: std::ptr::null_mut::<unique_ptr_i32>(),
            buffer_end_: std::ptr::null_mut::<unique_ptr_i32>(),
            head_: std::ptr::null_mut::<unique_ptr_i32>(),
            tail_: std::ptr::null_mut::<unique_ptr_i32>(),
        }
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline]
    pub unsafe fn new(allocator: CountingAllocator_i32) -> Self {
        Self {
            allocator_: allocator,
            buffer_: std::ptr::null_mut::<i32>(),
            buffer_end_: std::ptr::null_mut::<i32>(),
            head_: std::ptr::null_mut::<i32>(),
            tail_: std::ptr::null_mut::<i32>(),
        }
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn new_GrowingCircularQueue_unique_ptr_i32_ref(other: *mut Self) -> Self {
        Self {
            buffer_: exchange_unique_ptr_i32_ptr_mutrtcvoid(
                &raw mut (*other).buffer_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            buffer_end_: exchange_unique_ptr_i32_ptr_mutrtcvoid(
                &raw mut (*other).buffer_end_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            head_: exchange_unique_ptr_i32_ptr_mutrtcvoid(
                &raw mut (*other).head_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            tail_: exchange_unique_ptr_i32_ptr_mutrtcvoid(
                &raw mut (*other).tail_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
        }
    }
}

impl GrowingCircularQueue_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::FreeStorage(this);
        }
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::FreeStorage(this);
        }
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::FreeStorage(this);
        }
    }
}

impl GrowingCircularQueue_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).head_.is_null() }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).head_.is_null() }
}

impl GrowingCircularQueue_i32 {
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
}

impl GrowingCircularQueue_unique_ptr_i32 {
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
}

impl GrowingCircularQueue_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end_, (*this).buffer_) as usize }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end_, (*this).buffer_) as usize }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end_, (*this).buffer_) as usize }
}

impl GrowingCircularQueue_i32 {
    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, value: i32) {
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue(this, value);
            return;
        }
        Self::EnqueueUnchecked(this, value);
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, value: i32) {
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue(this, value);
            return;
        }
        Self::EnqueueUnchecked(this, value);
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, mut value: unique_ptr_i32) {
        let _value = rt::guard(&raw mut value);
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue(this, unique_ptr_i32::new(&raw mut value));
            return;
        }
        Self::EnqueueUnchecked(this, unique_ptr_i32::new(&raw mut value));
    }
}

impl GrowingCircularQueue_i32 {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> i32 {
        let result = *(*this).head_;
        (*this).head_ = (*this).head_.add(1);
        if (*this).head_ == (*this).buffer_end_ {
            (*this).head_ = (*this).buffer_;
        }
        if (*this).head_ == (*this).tail_ {
            (*this).head_ = std::ptr::null_mut::<i32>();
        }
        result
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> i32 {
        let result = *(*this).head_;
        (*this).head_ = (*this).head_.add(1);
        if (*this).head_ == (*this).buffer_end_ {
            (*this).head_ = (*this).buffer_;
        }
        if (*this).head_ == (*this).tail_ {
            (*this).head_ = std::ptr::null_mut::<i32>();
        }
        result
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> unique_ptr_i32 {
        let mut result = unique_ptr_i32::new((*this).head_);
        let _result = rt::guard(&raw mut result);
        destroy_at_unique_ptr_i32((*this).head_);
        (*this).head_ = (*this).head_.add(1);
        if (*this).head_ == (*this).buffer_end_ {
            (*this).head_ = (*this).buffer_;
        }
        if (*this).head_ == (*this).tail_ {
            (*this).head_ = std::ptr::null_mut::<unique_ptr_i32>();
        }
        _result.forget();
        result
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        Self::DestroyElements(this);
        (*this).head_ = std::ptr::null_mut::<unique_ptr_i32>();
        (*this).tail_ = (*this).buffer_;
    }
}

impl GrowingCircularQueue_i32 {
    #[inline(always)]
    pub unsafe fn EnqueueUnchecked(this: *mut Self, value: i32) {
        if (*this).head_.is_null() {
            (*this).head_ = (*this).tail_;
        }
        construct_at_i32_i32_i32_ptr((*this).tail_, value);
        (*this).tail_ = (*this).tail_.add(1);
        if (*this).tail_ == (*this).buffer_end_ {
            (*this).tail_ = (*this).buffer_;
        }
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline(always)]
    pub unsafe fn EnqueueUnchecked(this: *mut Self, value: i32) {
        if (*this).head_.is_null() {
            (*this).head_ = (*this).tail_;
        }
        construct_at_i32_i32_i32_ptr((*this).tail_, value);
        (*this).tail_ = (*this).tail_.add(1);
        if (*this).tail_ == (*this).buffer_end_ {
            (*this).tail_ = (*this).buffer_;
        }
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline(always)]
    pub unsafe fn EnqueueUnchecked(this: *mut Self, mut value: unique_ptr_i32) {
        let _value = rt::guard(&raw mut value);
        if (*this).head_.is_null() {
            (*this).head_ = (*this).tail_;
        }
        construct_at_unique_ptr_i32_f448((*this).tail_, &raw mut value);
        (*this).tail_ = (*this).tail_.add(1);
        if (*this).tail_ == (*this).buffer_end_ {
            (*this).tail_ = (*this).buffer_;
        }
    }
}

impl GrowingCircularQueue_i32 {
    #[inline(never)]
    pub unsafe fn GrowAndEnqueue(this: *mut Self, value: i32) {
        Self::Grow(this);
        Self::EnqueueUnchecked(this, value);
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline(never)]
    pub unsafe fn GrowAndEnqueue(this: *mut Self, value: i32) {
        Self::Grow(this);
        Self::EnqueueUnchecked(this, value);
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline(never)]
    pub unsafe fn GrowAndEnqueue(this: *mut Self, mut value: unique_ptr_i32) {
        let _value = rt::guard(&raw mut value);
        Self::Grow(this);
        Self::EnqueueUnchecked(this, unique_ptr_i32::new(&raw mut value));
    }
}

impl GrowingCircularQueue_i32 {
    #[inline]
    pub unsafe fn Grow(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ = allocator_i32::allocate(this as *mut allocator_i32, Self::kInitialCapacity);
            (*this).buffer_end_ = (*this).buffer_.add(Self::kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = allocator_i32::allocate(this as *mut allocator_i32, new_capacity);
        let mid = uninitialized_move_i32_ptr_i32_ptr((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = uninitialized_move_i32_ptr_i32_ptr((*this).buffer_, (*this).head_, mid);
        allocator_i32::deallocate(this as *mut allocator_i32, (*this).buffer_, old_capacity);
        (*this).buffer_ = new_buffer;
        (*this).buffer_end_ = new_buffer.add(new_capacity);
        (*this).head_ = new_buffer;
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline]
    pub unsafe fn Grow(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ = CountingAllocator_i32::allocate(&raw mut (*this).allocator_, Self::kInitialCapacity);
            (*this).buffer_end_ = (*this).buffer_.add(Self::kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = CountingAllocator_i32::allocate(&raw mut (*this).allocator_, new_capacity);
        let mid = uninitialized_move_i32_ptr_i32_ptr((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = uninitialized_move_i32_ptr_i32_ptr((*this).buffer_, (*this).head_, mid);
        CountingAllocator_i32::deallocate(&raw mut (*this).allocator_, (*this).buffer_, old_capacity);
        (*this).buffer_ = new_buffer;
        (*this).buffer_end_ = new_buffer.add(new_capacity);
        (*this).head_ = new_buffer;
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline]
    pub unsafe fn Grow(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ =
                allocator_unique_ptr_i32::allocate(this as *mut allocator_unique_ptr_i32, Self::kInitialCapacity);
            (*this).buffer_end_ = (*this).buffer_.add(Self::kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = allocator_unique_ptr_i32::allocate(this as *mut allocator_unique_ptr_i32, new_capacity);
        let mid = uninitialized_move_b6d6((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = uninitialized_move_b6d6((*this).buffer_, (*this).head_, mid);
        destroy_unique_ptr_i32_ptr((*this).buffer_, (*this).buffer_end_);
        allocator_unique_ptr_i32::deallocate(this as *mut allocator_unique_ptr_i32, (*this).buffer_, old_capacity);
        (*this).buffer_ = new_buffer;
        (*this).buffer_end_ = new_buffer.add(new_capacity);
        (*this).head_ = new_buffer;
    }

    #[inline]
    pub unsafe fn DestroyElements(this: *mut Self) {
        if !Self::empty(this) {
            if (*this).tail_ > (*this).head_ {
                destroy_unique_ptr_i32_ptr((*this).head_, (*this).tail_);
            } else {
                destroy_unique_ptr_i32_ptr((*this).head_, (*this).buffer_end_);
                destroy_unique_ptr_i32_ptr((*this).buffer_, (*this).tail_);
            }
        }
    }
}

impl GrowingCircularQueue_i32 {
    #[inline(never)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        allocator_i32::deallocate(this as *mut allocator_i32, (*this).buffer_, Self::capacity(this));
    }
}

impl GrowingCircularQueue_i32_CountingAllocator_i32 {
    #[inline(never)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        CountingAllocator_i32::deallocate(&raw mut (*this).allocator_, (*this).buffer_, Self::capacity(this));
    }
}

impl GrowingCircularQueue_unique_ptr_i32 {
    #[inline(never)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        Self::DestroyElements(this);
        allocator_unique_ptr_i32::deallocate(
            this as *mut allocator_unique_ptr_i32,
            (*this).buffer_,
            Self::capacity(this),
        );
    }
}
