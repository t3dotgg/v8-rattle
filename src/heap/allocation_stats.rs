// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-stats.h

use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::src::heap::base_page::BasePage;
use rt::{Place as _, Ptr, Text as _};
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
    pub capacity: atomic<usize, __atomic_base<usize>>,
    /// |max_capacity|: The maximum capacity ever observed.
    pub max_capacity: usize,
    /// |size|: The number of allocated bytes.
    pub size: atomic<usize, __atomic_base<usize>>,
}

impl AllocationStats {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().capacity = atomic::<usize, __atomic_base<usize>>::new();
        self.m().size = atomic::<usize, __atomic_base<usize>>::new();
        self.clear();
    }

    #[inline]
    pub unsafe fn assign(&self, stats: Ptr<Self>) -> Ptr<Self> {
        self.capacity.assign(stats.capacity.load(MEMORY_ORDER_SEQ_CST));
        self.m().max_capacity = stats.max_capacity;
        self.size.store(stats.size.to_value(), MEMORY_ORDER_SEQ_CST);
        self.p()
    }

    /// Zero out all the allocation statistics (i.e., no capacity).
    #[inline]
    pub unsafe fn clear(&self) {
        self.capacity.assign(0);
        self.m().max_capacity = 0;
        self.clear_size();
    }

    #[inline]
    pub unsafe fn clear_size(&self) { self.size.assign(0); }

    /// Accessors for the allocation statistics.
    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.capacity.to_value() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size.to_value() }

    #[inline]
    pub unsafe fn increase_allocated_bytes(&self, bytes: usize, page: Ptr<BasePage>) {
        rt::dcheck!(!false || is_aligned_usize_isize(bytes, OBJECT_ALIGNMENT8_GB_HEAP));
        self.size.fetch_add(bytes, MEMORY_ORDER_SEQ_CST);
    }

    #[inline]
    pub unsafe fn decrease_allocated_bytes(&self, bytes: usize, page: Ptr<BasePage>) {
        // DCHECK_GE(size, bytes);
        self.size.fetch_sub(bytes, MEMORY_ORDER_SEQ_CST);
    }

    #[inline]
    pub unsafe fn decrease_capacity(&self, bytes: usize) {
        // DCHECK_GE(capacity, bytes);
        // DCHECK_GE(capacity - bytes, size);
        self.capacity.sub_assign(bytes);
    }

    #[inline]
    pub unsafe fn increase_capacity(&self, bytes: usize) {
        // DCHECK_GE(capacity + bytes, capacity);
        self.capacity.add_assign(bytes);
        if self.capacity.to_value() > self.max_capacity {
            self.m().max_capacity = self.capacity.to_value();
        }
    }
}
