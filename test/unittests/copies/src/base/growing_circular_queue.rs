// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/growing-circular-queue.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::uninitialized_algorithms::__Cr_uninitialized_move_T_T_T_263_ec7d7;
use crate::lib::__memory::unique_ptr::unique_ptr_i32;
use crate::lib::__utility::exchange::__Cr_exchange_T_mutrtcvoid_ref_42_f4029;
use crate::src::base::growing_circular_queue::{
    base_GrowingCircularQueue_213cd, base_GrowingCircularQueue_a8fd5, kInitialCapacity,
};
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::test_::unittests::base::growing_circular_queue_unittest::CountingAllocator_i32;
use crate::test_::unittests::copies::lib::__memory::construct_at::destroy_at_unique_ptr_i32;
use crate::test_::unittests::copies::lib::__memory::destroy::destroy_unique_ptr_i32_ptr;
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::uninitialized_move_b6d6;

/// A dynamically growing FIFO circular queue backed by an `Allocator`-allocated
/// buffer and two pointers (`head_` and `tail_`).
///
/// Invariants:
/// - When empty: `head_ == nullptr` (`tail_` is `nullptr` if unallocated, or in
///   `[buffer_, buffer_end_)` if allocated).
/// - When non-empty: `head_` points to the next element to be dequeued, and
///   `tail_` points to the next slot to be written on enqueue.
/// - When full (or unallocated): `head_ == tail_`.
impl rt::Destroy for base_GrowingCircularQueue_213cd<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_GrowingCircularQueue_213cd<i32>) {
        base_GrowingCircularQueue_213cd::<i32>::base_dtor_d06f2(this)
    }
}

impl rt::Destroy for base_GrowingCircularQueue_a8fd5<i32, CountingAllocator_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_GrowingCircularQueue_a8fd5<i32, CountingAllocator_i32>) {
        base_GrowingCircularQueue_a8fd5::<i32, CountingAllocator_i32>::base_dtor_260c4(this)
    }
}

impl rt::Destroy for base_GrowingCircularQueue_213cd<unique_ptr_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_GrowingCircularQueue_213cd<unique_ptr_i32>) {
        base_GrowingCircularQueue_213cd::<unique_ptr_i32>::base_dtor_f7dbe(this)
    }
}

pub static GrowingCircularQueue_i32_kInitialCapacity_: rt::Const<usize> = rt::Const::new(kInitialCapacity);

impl base_GrowingCircularQueue_213cd<unique_ptr_i32> {
    #[inline]
    pub unsafe fn new_GrowingCircularQueue_unique_ptr_i32_ref(other: *mut Self) -> Self {
        Self {
            buffer_: __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<unique_ptr_i32>(
                &raw mut (*other).buffer_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            buffer_end_: __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<unique_ptr_i32>(
                &raw mut (*other).buffer_end_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            head_: __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<unique_ptr_i32>(
                &raw mut (*other).head_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            tail_: __Cr_exchange_T_mutrtcvoid_ref_42_f4029::<unique_ptr_i32>(
                &raw mut (*other).tail_,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
        }
    }

    #[inline]
    pub unsafe fn base_dtor_f7dbe(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::base_FreeStorage_4593c(this);
        }
    }

    #[inline]
    pub unsafe fn Enqueue_unique_ptr_i32(this: *mut Self, mut value: unique_ptr_i32) {
        let _value = rt::guard(&raw mut value);
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue_unique_ptr_i32(this, unique_ptr_i32::new(&raw mut value));
            return;
        }
        Self::EnqueueUnchecked_unique_ptr_i32(this, unique_ptr_i32::new(&raw mut value));
    }

    #[inline]
    pub unsafe fn base_Dequeue_5139a(this: *mut Self) -> unique_ptr_i32 {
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
        core::mem::forget(_result);
        result
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        Self::DestroyElements(this);
        (*this).head_ = std::ptr::null_mut::<unique_ptr_i32>();
        (*this).tail_ = (*this).buffer_;
    }

    #[inline(always)]
    pub unsafe fn EnqueueUnchecked_unique_ptr_i32(this: *mut Self, mut value: unique_ptr_i32) {
        let _value = rt::guard(&raw mut value);
        if (*this).head_.is_null() {
            (*this).head_ = (*this).tail_;
        }
        __Cr_construct_at_T_T_35_d9053::<unique_ptr_i32>((*this).tail_, unique_ptr_i32::new(&raw mut value));
        (*this).tail_ = (*this).tail_.add(1);
        if (*this).tail_ == (*this).buffer_end_ {
            (*this).tail_ = (*this).buffer_;
        }
    }

    #[inline(never)]
    pub unsafe fn GrowAndEnqueue_unique_ptr_i32(this: *mut Self, mut value: unique_ptr_i32) {
        let _value = rt::guard(&raw mut value);
        Self::base_Grow_31765(this);
        Self::EnqueueUnchecked_unique_ptr_i32(this, unique_ptr_i32::new(&raw mut value));
    }

    #[inline]
    pub unsafe fn base_Grow_31765(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ = allocator::<unique_ptr_i32>::__Cr_allocate_usize_4c8a3(
                &raw mut (*this).buffer_ as *mut allocator<unique_ptr_i32>,
                kInitialCapacity,
            );
            (*this).buffer_end_ = (*this).buffer_.add(kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = allocator::<unique_ptr_i32>::__Cr_allocate_usize_4c8a3(
            &raw mut (*this).buffer_ as *mut allocator<unique_ptr_i32>,
            new_capacity,
        );
        let mid = uninitialized_move_b6d6((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = uninitialized_move_b6d6((*this).buffer_, (*this).head_, mid);
        destroy_unique_ptr_i32_ptr((*this).buffer_, (*this).buffer_end_);
        allocator::<unique_ptr_i32>::__Cr_deallocate_T_usize_9d1a1(
            &raw mut (*this).buffer_ as *mut allocator<unique_ptr_i32>,
            (*this).buffer_,
            old_capacity,
        );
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

    #[inline(never)]
    pub unsafe fn base_FreeStorage_4593c(this: *mut Self) {
        Self::DestroyElements(this);
        allocator::<unique_ptr_i32>::__Cr_deallocate_T_usize_9d1a1(
            &raw mut (*this).buffer_ as *mut allocator<unique_ptr_i32>,
            (*this).buffer_,
            Self::capacity(this),
        );
    }
}

impl base_GrowingCircularQueue_213cd<i32> {
    #[inline]
    pub unsafe fn base_dtor_d06f2(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::base_FreeStorage_96066(this);
        }
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, value: i32) {
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue(this, value);
            return;
        }
        Self::EnqueueUnchecked(this, value);
    }

    #[inline]
    pub unsafe fn base_Dequeue_9171a(this: *mut Self) -> i32 {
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

    #[inline(always)]
    pub unsafe fn EnqueueUnchecked(this: *mut Self, value: i32) {
        if (*this).head_.is_null() {
            (*this).head_ = (*this).tail_;
        }
        __Cr_construct_at_T_T_35_d9053::<i32>((*this).tail_, value);
        (*this).tail_ = (*this).tail_.add(1);
        if (*this).tail_ == (*this).buffer_end_ {
            (*this).tail_ = (*this).buffer_;
        }
    }

    #[inline(never)]
    pub unsafe fn GrowAndEnqueue(this: *mut Self, value: i32) {
        Self::base_Grow_a6f75(this);
        Self::EnqueueUnchecked(this, value);
    }

    #[inline]
    pub unsafe fn base_Grow_a6f75(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ = allocator::<i32>::__Cr_allocate_usize_4c8a3(
                &raw mut (*this).buffer_ as *mut allocator<i32>,
                kInitialCapacity,
            );
            (*this).buffer_end_ = (*this).buffer_.add(kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer =
            allocator::<i32>::__Cr_allocate_usize_4c8a3(&raw mut (*this).buffer_ as *mut allocator<i32>, new_capacity);
        let mid = __Cr_uninitialized_move_T_T_T_263_ec7d7::<i32>((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = __Cr_uninitialized_move_T_T_T_263_ec7d7::<i32>((*this).buffer_, (*this).head_, mid);
        allocator::<i32>::__Cr_deallocate_T_usize_9d1a1(
            &raw mut (*this).buffer_ as *mut allocator<i32>,
            (*this).buffer_,
            old_capacity,
        );
        (*this).buffer_ = new_buffer;
        (*this).buffer_end_ = new_buffer.add(new_capacity);
        (*this).head_ = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorage_96066(this: *mut Self) {
        allocator::<i32>::__Cr_deallocate_T_usize_9d1a1(
            &raw mut (*this).buffer_ as *mut allocator<i32>,
            (*this).buffer_,
            Self::capacity(this),
        );
    }
}

impl base_GrowingCircularQueue_a8fd5<i32, CountingAllocator_i32> {
    #[inline]
    pub unsafe fn base_dtor_260c4(this: *mut Self) {
        if !(*this).buffer_.is_null() {
            Self::base_FreeStorage_30aa2(this);
        }
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, value: i32) {
        if (*this).head_ == (*this).tail_ {
            Self::GrowAndEnqueue(this, value);
            return;
        }
        Self::EnqueueUnchecked(this, value);
    }

    #[inline(never)]
    pub unsafe fn GrowAndEnqueue(this: *mut Self, value: i32) {
        Self::base_Grow_bac62(this);
        Self::EnqueueUnchecked(this, value);
    }

    #[inline]
    pub unsafe fn base_Grow_bac62(this: *mut Self) {
        if (*this).buffer_.is_null() {
            (*this).buffer_ = CountingAllocator_i32::allocate(&raw mut (*this).allocator_, kInitialCapacity);
            (*this).buffer_end_ = (*this).buffer_.add(kInitialCapacity);
            (*this).tail_ = (*this).buffer_;
            return;
        }
        let old_capacity = Self::capacity(this);
        let _cmp = CmpLEImpl_usize_usize(old_capacity, usize::MAX / 2);
        rt::check!(_cmp, V8_Fatal, c"old_capacity <= std::numeric_limits<size_t>::max() / 2");
        let new_capacity: usize = 2usize.wrapping_mul(old_capacity);
        let new_buffer = CountingAllocator_i32::allocate(&raw mut (*this).allocator_, new_capacity);
        let mid = __Cr_uninitialized_move_T_T_T_263_ec7d7::<i32>((*this).head_, (*this).buffer_end_, new_buffer);
        (*this).tail_ = __Cr_uninitialized_move_T_T_T_263_ec7d7::<i32>((*this).buffer_, (*this).head_, mid);
        CountingAllocator_i32::deallocate(&raw mut (*this).allocator_, (*this).buffer_, old_capacity);
        (*this).buffer_ = new_buffer;
        (*this).buffer_end_ = new_buffer.add(new_capacity);
        (*this).head_ = new_buffer;
    }

    #[inline(never)]
    pub unsafe fn base_FreeStorage_30aa2(this: *mut Self) {
        CountingAllocator_i32::deallocate(&raw mut (*this).allocator_, (*this).buffer_, Self::capacity(this));
    }
}
