// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::memory::{
    allocator, construct_at_with_value, default_delete, uninitialized_move, uninitialized_move_2, unique_ptr,
};
use crate::lib::utility::exchange;
use crate::src::base::growing_circular_queue::{GrowingCircularQueue, GrowingCircularQueueAllocator, INITIAL_CAPACITY};
use crate::src::base::logging::check_le;
use crate::test_::unittests::base::growing_circular_queue_unittest::CountingAllocator;
use crate::test_::unittests::copies::lib::memory::{destroy, destroy_at_i32};
use rt::{Place as _, Ptr, Text as _};

pub static INITIAL_CAPACITY_STATIC: rt::Const<usize> = rt::Const::new(INITIAL_CAPACITY);

impl GrowingCircularQueueAllocator<unique_ptr<i32, default_delete<i32>>> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            buffer: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.buffer.p(), Ptr::to(&mut Ptr::null())),
            buffer_end: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.buffer_end.p(), Ptr::to(&mut Ptr::null())),
            head: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.head.p(), Ptr::to(&mut Ptr::null())),
            tail: exchange::<_, _, Ptr<Ptr<rt::c_void>>>(other.tail.p(), Ptr::to(&mut Ptr::null())),
        }
    }

    #[inline]
    pub unsafe fn enqueue(&self, mut value: unique_ptr<i32, default_delete<i32>>) {
        let _value = rt::guard(value.p());
        if self.head == self.tail {
            self.grow_and_enqueue(unique_ptr::new_move(value.p()));
            return;
        }
        self.enqueue_unchecked(unique_ptr::new_move(value.p()));
    }

    #[inline]
    pub unsafe fn dequeue(&self) -> unique_ptr<i32, default_delete<i32>> {
        // DCHECK(!empty());
        let mut result = unique_ptr::new_move(self.head);
        let _result = rt::guard(result.p());
        destroy_at_i32(self.head);
        self.m().head = self.head.add(1);
        if self.head == self.buffer_end {
            self.m().head = self.buffer;
        }
        if self.head == self.tail {
            self.m().head = Ptr::null();
        }
        core::mem::forget(_result);
        result
    }

    #[inline]
    pub unsafe fn clear(&self) {
        self.destroy_elements();
        self.m().head = Ptr::null();
        self.m().tail = self.buffer;
    }

    #[inline(always)]
    pub unsafe fn enqueue_unchecked(&self, mut value: unique_ptr<i32, default_delete<i32>>) {
        let _value = rt::guard(value.p());
        // DCHECK_NE(head, tail);
        if self.head.is_null() {
            self.m().head = self.tail;
        }
        construct_at_with_value(self.tail, unique_ptr::new_move(value.p()));
        self.m().tail = self.tail.add(1);
        if self.tail == self.buffer_end {
            self.m().tail = self.buffer;
        }
    }

    #[inline(never)]
    pub unsafe fn grow_and_enqueue(&self, mut value: unique_ptr<i32, default_delete<i32>>) {
        let _value = rt::guard(value.p());
        self.grow();
        self.enqueue_unchecked(unique_ptr::new_move(value.p()));
    }

    #[inline]
    pub unsafe fn grow(&self) {
        // DCHECK_EQ(head, tail);
        if self.buffer.is_null() {
            self.m().buffer =
                self.buffer.p().cast::<allocator<unique_ptr<i32, default_delete<i32>>>>().allocate(INITIAL_CAPACITY);
            self.m().buffer_end = self.buffer.add(INITIAL_CAPACITY);
            self.m().tail = self.buffer;
            return;
        }
        let old_capacity = self.capacity();
        check_le!(old_capacity, usize::MAX / 2, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer =
            self.buffer.p().cast::<allocator<unique_ptr<i32, default_delete<i32>>>>().allocate(new_capacity);
        let mid = uninitialized_move_2(self.head, self.buffer_end, new_buffer);
        self.m().tail = uninitialized_move_2(self.buffer, self.head, mid);
        destroy(self.buffer, self.buffer_end);
        self.buffer.p().cast::<allocator<unique_ptr<i32, default_delete<i32>>>>().deallocate(self.buffer, old_capacity);
        self.m().buffer = new_buffer;
        self.m().buffer_end = new_buffer.add(new_capacity);
        self.m().head = new_buffer;
    }

    #[inline]
    pub unsafe fn destroy_elements(&self) {
        if !self.empty() {
            if self.tail > self.head {
                destroy(self.head, self.tail);
            } else {
                destroy(self.head, self.buffer_end);
                destroy(self.buffer, self.tail);
            }
        }
    }

    #[inline(never)]
    pub unsafe fn free_storage(&self) {
        self.destroy_elements();
        self.buffer
            .p()
            .cast::<allocator<unique_ptr<i32, default_delete<i32>>>>()
            .deallocate(self.buffer, self.capacity());
    }
}

impl GrowingCircularQueueAllocator<i32> {
    #[inline]
    pub unsafe fn enqueue(&self, value: i32) {
        if self.head == self.tail {
            self.grow_and_enqueue(value);
            return;
        }
        self.enqueue_unchecked(value);
    }

    #[inline]
    pub unsafe fn dequeue(&self) -> i32 {
        // DCHECK(!empty());
        let result = *self.head;
        self.m().head = self.head.add(1);
        if self.head == self.buffer_end {
            self.m().head = self.buffer;
        }
        if self.head == self.tail {
            self.m().head = Ptr::null();
        }
        result
    }

    #[inline(always)]
    pub unsafe fn enqueue_unchecked(&self, value: i32) {
        // DCHECK_NE(head, tail);
        if self.head.is_null() {
            self.m().head = self.tail;
        }
        construct_at_with_value(self.tail, value);
        self.m().tail = self.tail.add(1);
        if self.tail == self.buffer_end {
            self.m().tail = self.buffer;
        }
    }

    #[inline(never)]
    pub unsafe fn grow_and_enqueue(&self, value: i32) {
        self.grow();
        self.enqueue_unchecked(value);
    }

    #[inline]
    pub unsafe fn grow(&self) {
        // DCHECK_EQ(head, tail);
        if self.buffer.is_null() {
            self.m().buffer = self.buffer.p().cast::<allocator<i32>>().allocate(INITIAL_CAPACITY);
            self.m().buffer_end = self.buffer.add(INITIAL_CAPACITY);
            self.m().tail = self.buffer;
            return;
        }
        let old_capacity = self.capacity();
        check_le!(old_capacity, usize::MAX / 2, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = self.buffer.p().cast::<allocator<i32>>().allocate(new_capacity);
        let mid = uninitialized_move(self.head, self.buffer_end, new_buffer);
        self.m().tail = uninitialized_move(self.buffer, self.head, mid);
        self.buffer.p().cast::<allocator<i32>>().deallocate(self.buffer, old_capacity);
        self.m().buffer = new_buffer;
        self.m().buffer_end = new_buffer.add(new_capacity);
        self.m().head = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn free_storage(&self) {
        self.buffer.p().cast::<allocator<i32>>().deallocate(self.buffer, self.capacity());
    }
}

impl GrowingCircularQueue<i32, CountingAllocator> {
    #[inline]
    pub unsafe fn grow(&self) {
        // DCHECK_EQ(head, tail);
        if self.buffer.is_null() {
            self.m().buffer = self.allocator.allocate(INITIAL_CAPACITY);
            self.m().buffer_end = self.buffer.add(INITIAL_CAPACITY);
            self.m().tail = self.buffer;
            return;
        }
        let old_capacity = self.capacity();
        check_le!(old_capacity, usize::MAX / 2, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = self.allocator.allocate(new_capacity);
        let mid = uninitialized_move(self.head, self.buffer_end, new_buffer);
        self.m().tail = uninitialized_move(self.buffer, self.head, mid);
        self.allocator.deallocate(self.buffer, old_capacity);
        self.m().buffer = new_buffer;
        self.m().buffer_end = new_buffer.add(new_capacity);
        self.m().head = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn free_storage(&self) { self.allocator.deallocate(self.buffer, self.capacity()); }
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
        GrowingCircularQueue::<i32, CountingAllocator>::destroy(&*this)
    }
}
