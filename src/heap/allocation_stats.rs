// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-stats.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::src::heap::base_page::BasePage;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::OBJECT_ALIGNMENT8_GB_HEAP, src::copies::base::macros::is_aligned_usize_isize};

/// An abstraction of the accounting statistics of a page-structured space.
///
/// The stats are only set by functions that ensure they stay balanced. These
/// functions increase or decrease one of the non-capacity stats in conjunction
/// with capacity, or else they always balance increases and decreases to the
/// non-capacity stats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationStats {
    /// |capacity|: The number of object-area bytes (i.e., not including page
    /// bookkeeping structures) currently in the space.
    /// During evacuation capacity of the main spaces is accessed from multiple
    /// threads to check the old generation hard limit.
    pub capacity: atomic<usize, AtomicBaseTrue<usize>>,
    /// |max_capacity|: The maximum capacity ever observed.
    pub max_capacity: usize,
    /// |size|: The number of allocated bytes.
    pub size: atomic<usize, AtomicBaseTrue<usize>>,
}

impl AllocationStats {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).capacity = atomic::new();
        (*this).size = atomic::new();
        Self::clear(this);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, stats: *const Self) -> *mut Self {
        atomic::assign(
            &raw mut (*this).capacity,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                &raw const (*stats).capacity.base.base,
                MEMORY_ORDER_SEQ_CST,
            ),
        );
        (*this).max_capacity = (*stats).max_capacity;
        __atomic_base::store(
            &raw mut (*this).size.base.base,
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*stats).size.base.base),
            MEMORY_ORDER_SEQ_CST,
        );
        this
    }

    /// Zero out all the allocation statistics (i.e., no capacity).
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        atomic::assign(&raw mut (*this).capacity, 0);
        (*this).max_capacity = 0;
        Self::clear_size(this);
    }

    #[inline]
    pub unsafe fn clear_size(this: *mut Self) { atomic::assign(&raw mut (*this).size, 0); }

    /// Accessors for the allocation statistics.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).capacity.base.base)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).size.base.base)
    }

    #[inline]
    pub unsafe fn increase_allocated_bytes(this: *mut Self, bytes: usize, page: *const BasePage) {
        rt::dcheck!(!false || is_aligned_usize_isize(bytes, OBJECT_ALIGNMENT8_GB_HEAP));
        AtomicBaseTrue::fetch_add(&raw mut (*this).size.base, bytes, MEMORY_ORDER_SEQ_CST);
    }

    #[inline]
    pub unsafe fn decrease_allocated_bytes(this: *mut Self, bytes: usize, page: *const BasePage) {
        rt::dcheck!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).size.base.base) >= bytes
        );
        AtomicBaseTrue::fetch_sub(&raw mut (*this).size.base, bytes, MEMORY_ORDER_SEQ_CST);
    }

    #[inline]
    pub unsafe fn decrease_capacity(this: *mut Self, bytes: usize) {
        rt::dcheck!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).capacity.base.base)
                >= bytes
        );
        rt::dcheck!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).capacity.base.base)
                .wrapping_sub(bytes)
                >= __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).size.base.base)
        );
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).capacity.base, bytes);
    }

    #[inline]
    pub unsafe fn increase_capacity(this: *mut Self, bytes: usize) {
        rt::dcheck!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).capacity.base.base)
                .wrapping_add(bytes)
                >= __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(
                    &raw const (*this).capacity.base.base
                )
        );
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).capacity.base, bytes);
        if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).capacity.base.base)
            > (*this).max_capacity
        {
            (*this).max_capacity =
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::to_usize(&raw const (*this).capacity.base.base);
        }
    }
}
