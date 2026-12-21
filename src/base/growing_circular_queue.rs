// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::memory::{construct_at_with_value, uninitialized_move};
use crate::src::base::logging::check_le;
use crate::src::heap::heap::StrongRootAllocatorUsize;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::growing_circular_queue_unittest::CountingAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};

/// A dynamically growing FIFO circular queue backed by an `Allocator`-allocated
/// buffer and two pointers (`head` and `tail`).
///
/// Invariants:
/// - When empty: `head == nullptr` (`tail` is `nullptr` if unallocated, or in
///   `[buffer, buffer_end)` if allocated).
/// - When non-empty: `head` points to the next element to be dequeued, and
///   `tail` points to the next slot to be written on enqueue.
/// - When full (or unallocated): `head == tail`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueAllocator<T> {
    pub buffer: Ptr<T>,
    pub buffer_end: Ptr<T>,
    pub head: Ptr<T>,
    pub tail: Ptr<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueue<T, Allocator> {
    pub allocator: Allocator,
    pub buffer: Ptr<T>,
    pub buffer_end: Ptr<T>,
    pub head: Ptr<T>,
    pub tail: Ptr<T>,
}

pub const INITIAL_CAPACITY: usize = 4;

impl<T: Copy> GrowingCircularQueueAllocator<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { buffer: Ptr::null(), buffer_end: Ptr::null(), head: Ptr::null(), tail: Ptr::null() }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: FreeStorage,
    {
        if !self.buffer.is_null() {
            <Self as FreeStorage>::free_storage(self);
        }
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.head.is_null() }

    #[inline]
    pub unsafe fn size(&self) -> usize {
        if self.empty() {
            return 0;
        }
        if self.tail > self.head {
            return rt::ptr_diff(self.tail, self.head) as usize;
        }
        self.capacity().wrapping_sub(rt::ptr_diff(self.head, self.tail) as usize)
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { rt::ptr_diff(self.buffer_end, self.buffer) as usize }
}

impl<T: Copy, Allocator: Copy> GrowingCircularQueue<T, Allocator> {
    #[inline]
    pub unsafe fn new(allocator: Allocator) -> Self {
        Self { allocator, buffer: Ptr::null(), buffer_end: Ptr::null(), head: Ptr::null(), tail: Ptr::null() }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: FreeStorage_2,
    {
        if !self.buffer.is_null() {
            <Self as FreeStorage_2>::free_storage(self);
        }
    }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { rt::ptr_diff(self.buffer_end, self.buffer) as usize }

    #[inline]
    pub unsafe fn enqueue(&self, value: T)
    where
        Self: Grow,
    {
        if self.head == self.tail {
            self.grow_and_enqueue(value);
            return;
        }
        self.enqueue_unchecked(value);
    }

    #[inline]
    pub unsafe fn dequeue(&self) -> T {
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
    pub unsafe fn enqueue_unchecked(&self, value: T) {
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
    pub unsafe fn grow_and_enqueue(&self, value: T)
    where
        Self: Grow,
    {
        <Self as Grow>::grow(self);
        self.enqueue_unchecked(value);
    }
}

impl GrowingCircularQueue<usize, StrongRootAllocatorUsize> {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.head.is_null() }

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

impl<T: Copy> rt::Destroy for GrowingCircularQueueAllocator<T>
where
    GrowingCircularQueueAllocator<T>: FreeStorage,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowingCircularQueueAllocator<T>) {
        GrowingCircularQueueAllocator::<T>::destroy(&*this)
    }
}

pub trait FreeStorage: Sized {
    unsafe fn free_storage(&self);
}

pub trait FreeStorage_2: Sized {
    unsafe fn free_storage(&self);
}

pub trait Grow: Sized {
    unsafe fn grow(&self);
}

#[cfg(feature = "unittests")]
rt::forward!(GrowingCircularQueue<i32, CountingAllocator> as Grow: grow(&self) = Self::grow);
rt::forward!(GrowingCircularQueue<usize, StrongRootAllocatorUsize> as Grow: grow(&self) = Self::grow);
#[cfg(feature = "unittests")]
rt::forward!(GrowingCircularQueueAllocator<i32> as FreeStorage: free_storage(&self) = Self::free_storage);
#[cfg(feature = "unittests")]
rt::forward!(GrowingCircularQueue<i32, CountingAllocator> as FreeStorage_2: free_storage(&self) = Self::free_storage);
#[cfg(feature = "unittests")]
rt::forward!(GrowingCircularQueueAllocator<unique_ptr<i32, default_delete<i32>>> as FreeStorage: free_storage(&self) = Self::free_storage);
rt::forward!(GrowingCircularQueue<usize, StrongRootAllocatorUsize> as FreeStorage_2: free_storage(&self) = Self::free_storage);
