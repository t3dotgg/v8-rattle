// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-stats.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::src::heap::base_page::BasePage;

/// An abstraction of the accounting statistics of a page-structured space.
///
/// The stats are only set by functions that ensure they stay balanced. These
/// functions increase or decrease one of the non-capacity stats in conjunction
/// with capacity, or else they always balance increases and decreases to the
/// non-capacity stats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationStats {
    /// |capacity_|: The number of object-area bytes (i.e., not including page
    /// bookkeeping structures) currently in the space.
    /// During evacuation capacity of the main spaces is accessed from multiple
    /// threads to check the old generation hard limit.
    pub capacity_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// |max_capacity_|: The maximum capacity ever observed.
    pub max_capacity_: usize,
    /// |size_|: The number of allocated bytes.
    pub size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

impl AllocationStats {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).capacity_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1();
        Self::Clear(this);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, stats: *const Self) -> *mut Self {
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*this).capacity_,
            __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*stats).capacity_.base.base,
                memory_order_seq_cst,
            ),
        );
        (*this).max_capacity_ = (*stats).max_capacity_;
        __atomic_base_usize_0::store(
            &raw mut (*this).size_.base.base,
            __atomic_base_usize_0::to_usize(&raw const (*stats).size_.base.base),
            memory_order_seq_cst,
        );
        this
    }

    /// Zero out all the allocation statistics (i.e., no capacity).
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).capacity_, 0);
        (*this).max_capacity_ = 0;
        Self::ClearSize(this);
    }

    #[inline]
    pub unsafe fn ClearSize(this: *mut Self) {
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).size_, 0);
    }

    /// Accessors for the allocation statistics.
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).capacity_.base.base)
    }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).size_.base.base)
    }

    #[inline]
    pub unsafe fn IncreaseAllocatedBytes(this: *mut Self, bytes: usize, page: *const BasePage) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(&raw mut (*this).size_.base, bytes, memory_order_seq_cst);
    }

    #[inline]
    pub unsafe fn DecreaseAllocatedBytes(this: *mut Self, bytes: usize, page: *const BasePage) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(&raw mut (*this).size_.base, bytes, memory_order_seq_cst);
    }

    #[inline]
    pub unsafe fn DecreaseCapacity(this: *mut Self, bytes: usize) {
        __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(&raw mut (*this).capacity_.base, bytes);
    }

    #[inline]
    pub unsafe fn IncreaseCapacity(this: *mut Self, bytes: usize) {
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*this).capacity_.base, bytes);
        if __atomic_base_usize_0::to_usize(&raw const (*this).capacity_.base.base) > (*this).max_capacity_ {
            (*this).max_capacity_ = __atomic_base_usize_0::to_usize(&raw const (*this).capacity_.base.base);
        }
    }
}
