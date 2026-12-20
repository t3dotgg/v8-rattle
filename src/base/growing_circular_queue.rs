// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::memory::{construct_at, uninitialized_move};
use crate::src::base::logging::check_le;
#[cfg(feature = "v8")]
use crate::src::copies::base::growing_circular_queue::INITIAL_CAPACITY;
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
    pub buffer: *mut T,
    pub buffer_end: *mut T,
    pub head: *mut T,
    pub tail: *mut T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueue<T, Allocator> {
    pub allocator: Allocator,
    pub buffer: *mut T,
    pub buffer_end: *mut T,
    pub head: *mut T,
    pub tail: *mut T,
}

impl<T: Copy> GrowingCircularQueueAllocator<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            buffer: std::ptr::null_mut::<T>(),
            buffer_end: std::ptr::null_mut::<T>(),
            head: std::ptr::null_mut::<T>(),
            tail: std::ptr::null_mut::<T>(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: FreeStorage,
    {
        if !(*this).buffer.is_null() {
            <Self as FreeStorage>::free_storage(this);
        }
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).head.is_null() }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::empty(this) {
            return 0;
        }
        if (*this).tail > (*this).head {
            return rt::ptr_diff((*this).tail, (*this).head) as usize;
        }
        Self::capacity(this).wrapping_sub(rt::ptr_diff((*this).head, (*this).tail) as usize)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end, (*this).buffer) as usize }
}

impl<T: Copy, Allocator: Copy> GrowingCircularQueue<T, Allocator> {
    #[inline]
    pub unsafe fn new(allocator: Allocator) -> Self {
        Self {
            allocator,
            buffer: std::ptr::null_mut::<T>(),
            buffer_end: std::ptr::null_mut::<T>(),
            head: std::ptr::null_mut::<T>(),
            tail: std::ptr::null_mut::<T>(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Allocator: Deallocate<T>,
    {
        if !(*this).buffer.is_null() {
            Self::free_storage(this);
        }
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).buffer_end, (*this).buffer) as usize }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn enqueue(this: *mut Self, value: T)
    where
        Allocator: Allocate<T> + Deallocate<T>,
    {
        if (*this).head == (*this).tail {
            Self::grow_and_enqueue(this, value);
            return;
        }
        Self::enqueue_unchecked(this, value);
    }

    #[inline]
    pub unsafe fn dequeue(this: *mut Self) -> T {
        let result = *(*this).head;
        (*this).head = (*this).head.add(1);
        if (*this).head == (*this).buffer_end {
            (*this).head = (*this).buffer;
        }
        if (*this).head == (*this).tail {
            (*this).head = std::ptr::null_mut::<T>();
        }
        result
    }

    #[inline(always)]
    pub unsafe fn enqueue_unchecked(this: *mut Self, value: T) {
        if (*this).head.is_null() {
            (*this).head = (*this).tail;
        }
        construct_at::<T>((*this).tail, value);
        (*this).tail = (*this).tail.add(1);
        if (*this).tail == (*this).buffer_end {
            (*this).tail = (*this).buffer;
        }
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_enqueue(this: *mut Self, value: T)
    where
        Allocator: Allocate<T> + Deallocate<T>,
    {
        Self::grow(this);
        Self::enqueue_unchecked(this, value);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn grow(this: *mut Self)
    where
        Allocator: Allocate<T> + Deallocate<T>,
    {
        if (*this).buffer.is_null() {
            (*this).buffer = <Allocator as Allocate<T>>::allocate(&raw mut (*this).allocator, INITIAL_CAPACITY);
            (*this).buffer_end = (*this).buffer.add(INITIAL_CAPACITY);
            (*this).tail = (*this).buffer;
            return;
        }
        let old_capacity = Self::capacity(this);
        check_le!(old_capacity, usize::MAX / 2, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = <Allocator as Allocate<T>>::allocate(&raw mut (*this).allocator, new_capacity);
        let mid = uninitialized_move::<*mut T, T>((*this).head, (*this).buffer_end, new_buffer);
        (*this).tail = uninitialized_move::<*mut T, T>((*this).buffer, (*this).head, mid);
        <Allocator as Deallocate<T>>::deallocate(&raw mut (*this).allocator, (*this).buffer, old_capacity);
        (*this).buffer = new_buffer;
        (*this).buffer_end = new_buffer.add(new_capacity);
        (*this).head = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn free_storage(this: *mut Self)
    where
        Allocator: Deallocate<T>,
    {
        <Allocator as Deallocate<T>>::deallocate(&raw mut (*this).allocator, (*this).buffer, Self::capacity(this));
    }
}

impl<T: Copy> rt::Destroy for GrowingCircularQueueAllocator<T>
where
    GrowingCircularQueueAllocator<T>: FreeStorage,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowingCircularQueueAllocator<T>) { GrowingCircularQueueAllocator::<T>::destroy(this) }
}

pub trait FreeStorage: Sized {
    unsafe fn free_storage(this: *mut Self);
}

pub trait Allocate<T>: Sized {
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut T;
}

pub trait Deallocate<T>: Sized {
    unsafe fn deallocate(this: *mut Self, __p: *mut T, __n: usize);
}

#[cfg(feature = "unittests")]
rt::forward!(GrowingCircularQueueAllocator<i32> as FreeStorage: free_storage(this: *mut Self) = GrowingCircularQueueAllocator::<i32>::free_storage);
#[cfg(feature = "unittests")]
rt::forward!(GrowingCircularQueueAllocator<unique_ptr<i32, default_delete<i32>>> as FreeStorage: free_storage(this: *mut Self) = GrowingCircularQueueAllocator::<unique_ptr<i32, default_delete<i32>>>::free_storage);
