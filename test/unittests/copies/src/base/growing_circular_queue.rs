// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::memory::{allocator, construct_at, default_delete, uninitialized_move, uninitialized_move_2, unique_ptr};
use crate::lib::utility::exchange;
use crate::src::base::growing_circular_queue::{GrowingCircularQueue, GrowingCircularQueueAllocator};
use crate::src::base::logging::check_le;
use crate::src::copies::base::growing_circular_queue::INITIAL_CAPACITY;
use crate::test_::unittests::base::growing_circular_queue_unittest::CountingAllocator;
use crate::test_::unittests::copies::lib::memory::{destroy, destroy_at_i32};

pub static INITIAL_CAPACITY_STATIC: rt::Const<usize> = rt::Const::new(INITIAL_CAPACITY);

impl GrowingCircularQueueAllocator<unique_ptr<i32, default_delete<i32>>> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            buffer: exchange::<*mut unique_ptr<i32, default_delete<i32>>, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).buffer,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            buffer_end: exchange::<*mut unique_ptr<i32, default_delete<i32>>, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).buffer_end,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            head: exchange::<*mut unique_ptr<i32, default_delete<i32>>, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).head,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            tail: exchange::<*mut unique_ptr<i32, default_delete<i32>>, *mut *mut rt::c_void, *mut rt::c_void>(
                &raw mut (*other).tail,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
        }
    }

    #[inline]
    pub unsafe fn enqueue(this: *mut Self, mut value: unique_ptr<i32, default_delete<i32>>) {
        let _value = rt::guard(&raw mut value);
        if (*this).head == (*this).tail {
            Self::grow_and_enqueue(this, unique_ptr::<i32, default_delete<i32>>::new_move(&raw mut value));
            return;
        }
        Self::enqueue_unchecked(this, unique_ptr::<i32, default_delete<i32>>::new_move(&raw mut value));
    }

    #[inline]
    pub unsafe fn dequeue(this: *mut Self) -> unique_ptr<i32, default_delete<i32>> {
        let mut result = unique_ptr::<i32, default_delete<i32>>::new_move((*this).head);
        let _result = rt::guard(&raw mut result);
        destroy_at_i32((*this).head);
        (*this).head = (*this).head.add(1);
        if (*this).head == (*this).buffer_end {
            (*this).head = (*this).buffer;
        }
        if (*this).head == (*this).tail {
            (*this).head = std::ptr::null_mut::<unique_ptr<i32, default_delete<i32>>>();
        }
        core::mem::forget(_result);
        result
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy_elements(this);
        (*this).head = std::ptr::null_mut::<unique_ptr<i32, default_delete<i32>>>();
        (*this).tail = (*this).buffer;
    }

    #[inline(always)]
    pub unsafe fn enqueue_unchecked(this: *mut Self, mut value: unique_ptr<i32, default_delete<i32>>) {
        let _value = rt::guard(&raw mut value);
        if (*this).head.is_null() {
            (*this).head = (*this).tail;
        }
        construct_at::<unique_ptr<i32, default_delete<i32>>>(
            (*this).tail,
            unique_ptr::<i32, default_delete<i32>>::new_move(&raw mut value),
        );
        (*this).tail = (*this).tail.add(1);
        if (*this).tail == (*this).buffer_end {
            (*this).tail = (*this).buffer;
        }
    }

    #[inline(never)]
    pub unsafe fn grow_and_enqueue(this: *mut Self, mut value: unique_ptr<i32, default_delete<i32>>) {
        let _value = rt::guard(&raw mut value);
        Self::grow(this);
        Self::enqueue_unchecked(this, unique_ptr::<i32, default_delete<i32>>::new_move(&raw mut value));
    }

    #[inline]
    pub unsafe fn grow(this: *mut Self) {
        if (*this).buffer.is_null() {
            (*this).buffer = allocator::<unique_ptr<i32, default_delete<i32>>>::allocate(
                &raw mut (*this).buffer as *mut allocator<unique_ptr<i32, default_delete<i32>>>,
                INITIAL_CAPACITY,
            );
            (*this).buffer_end = (*this).buffer.add(INITIAL_CAPACITY);
            (*this).tail = (*this).buffer;
            return;
        }
        let old_capacity = Self::capacity(this);
        check_le!(old_capacity, usize::MAX / 2, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = allocator::<unique_ptr<i32, default_delete<i32>>>::allocate(
            &raw mut (*this).buffer as *mut allocator<unique_ptr<i32, default_delete<i32>>>,
            new_capacity,
        );
        let mid =
            uninitialized_move_2::<unique_ptr<i32, default_delete<i32>>>((*this).head, (*this).buffer_end, new_buffer);
        (*this).tail = uninitialized_move_2::<unique_ptr<i32, default_delete<i32>>>((*this).buffer, (*this).head, mid);
        destroy((*this).buffer, (*this).buffer_end);
        allocator::<unique_ptr<i32, default_delete<i32>>>::deallocate(
            &raw mut (*this).buffer as *mut allocator<unique_ptr<i32, default_delete<i32>>>,
            (*this).buffer,
            old_capacity,
        );
        (*this).buffer = new_buffer;
        (*this).buffer_end = new_buffer.add(new_capacity);
        (*this).head = new_buffer;
    }

    #[inline]
    pub unsafe fn destroy_elements(this: *mut Self) {
        if !Self::empty(this) {
            if (*this).tail > (*this).head {
                destroy((*this).head, (*this).tail);
            } else {
                destroy((*this).head, (*this).buffer_end);
                destroy((*this).buffer, (*this).tail);
            }
        }
    }

    #[inline(never)]
    pub unsafe fn free_storage(this: *mut Self) {
        Self::destroy_elements(this);
        allocator::<unique_ptr<i32, default_delete<i32>>>::deallocate(
            &raw mut (*this).buffer as *mut allocator<unique_ptr<i32, default_delete<i32>>>,
            (*this).buffer,
            Self::capacity(this),
        );
    }
}

impl GrowingCircularQueueAllocator<i32> {
    #[inline]
    pub unsafe fn enqueue(this: *mut Self, value: i32) {
        if (*this).head == (*this).tail {
            Self::grow_and_enqueue(this, value);
            return;
        }
        Self::enqueue_unchecked(this, value);
    }

    #[inline]
    pub unsafe fn dequeue(this: *mut Self) -> i32 {
        let result = *(*this).head;
        (*this).head = (*this).head.add(1);
        if (*this).head == (*this).buffer_end {
            (*this).head = (*this).buffer;
        }
        if (*this).head == (*this).tail {
            (*this).head = std::ptr::null_mut::<i32>();
        }
        result
    }

    #[inline(always)]
    pub unsafe fn enqueue_unchecked(this: *mut Self, value: i32) {
        if (*this).head.is_null() {
            (*this).head = (*this).tail;
        }
        construct_at::<i32>((*this).tail, value);
        (*this).tail = (*this).tail.add(1);
        if (*this).tail == (*this).buffer_end {
            (*this).tail = (*this).buffer;
        }
    }

    #[inline(never)]
    pub unsafe fn grow_and_enqueue(this: *mut Self, value: i32) {
        Self::grow(this);
        Self::enqueue_unchecked(this, value);
    }

    #[inline]
    pub unsafe fn grow(this: *mut Self) {
        if (*this).buffer.is_null() {
            (*this).buffer =
                allocator::<i32>::allocate(&raw mut (*this).buffer as *mut allocator<i32>, INITIAL_CAPACITY);
            (*this).buffer_end = (*this).buffer.add(INITIAL_CAPACITY);
            (*this).tail = (*this).buffer;
            return;
        }
        let old_capacity = Self::capacity(this);
        check_le!(old_capacity, usize::MAX / 2, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = allocator::<i32>::allocate(&raw mut (*this).buffer as *mut allocator<i32>, new_capacity);
        let mid = uninitialized_move::<*mut i32, i32>((*this).head, (*this).buffer_end, new_buffer);
        (*this).tail = uninitialized_move::<*mut i32, i32>((*this).buffer, (*this).head, mid);
        allocator::<i32>::deallocate(&raw mut (*this).buffer as *mut allocator<i32>, (*this).buffer, old_capacity);
        (*this).buffer = new_buffer;
        (*this).buffer_end = new_buffer.add(new_capacity);
        (*this).head = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn free_storage(this: *mut Self) {
        allocator::<i32>::deallocate(
            &raw mut (*this).buffer as *mut allocator<i32>,
            (*this).buffer,
            Self::capacity(this),
        );
    }
}

/// A dynamically growing FIFO circular queue backed by an `Allocator`-allocated
/// buffer and two pointers (`head` and `tail`).
///
/// Invariants:
/// - When empty: `head == nullptr` (`tail` is `nullptr` if unallocated, or in
///   `[buffer, buffer_end)` if allocated).
/// - When non-empty: `head` points to the next element to be dequeued, and
///   `tail` points to the next slot to be written on enqueue.
/// - When full (or unallocated): `head == tail`.
impl rt::Destroy for GrowingCircularQueue<i32, CountingAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowingCircularQueue<i32, CountingAllocator>) {
        GrowingCircularQueue::<i32, CountingAllocator>::destroy(this)
    }
}
