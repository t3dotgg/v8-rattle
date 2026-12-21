// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/process-heap-statistics.cc, src/heap/cppgc-internal/process-heap-statistics.h

use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollectorAllocationObserver;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::atomic::{__atomic_base, atomic};
#[cfg(feature = "libv8.so")]
use crate::imports::{TOTAL_ALLOCATED_OBJECT_SIZE, TOTAL_ALLOCATED_SPACE};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessHeapStatisticsUpdater {
    pub _empty: u8,
}

/// Allocation observer implementation for heaps should register to contribute
/// to ProcessHeapStatistics. The heap is responsible for allocating and
/// registering the observer impl with its stats collector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverImpl {
    pub base: StatsCollectorAllocationObserver,
    pub object_size_changes_since_last_reset: usize,
}

rt::derives!(AllocationObserverImpl, base: StatsCollectorAllocationObserver);

impl AllocationObserverImpl {
    #[inline]
    pub unsafe fn allocated_object_size_increased(&self, bytes: usize) {
        ProcessHeapStatisticsUpdater::increase_total_allocated_object_size(bytes);
        self.m().object_size_changes_since_last_reset = self.object_size_changes_since_last_reset.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn allocated_object_size_decreased(&self, bytes: usize) {
        ProcessHeapStatisticsUpdater::decrease_total_allocated_object_size(bytes);
        self.m().object_size_changes_since_last_reset = self.object_size_changes_since_last_reset.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn reset_allocated_object_size(&self, bytes: usize) {
        ProcessHeapStatisticsUpdater::decrease_total_allocated_object_size(self.object_size_changes_since_last_reset);
        ProcessHeapStatisticsUpdater::increase_total_allocated_object_size(bytes);
        self.m().object_size_changes_since_last_reset = bytes;
    }

    #[inline]
    pub unsafe fn allocated_size_increased(&self, bytes: usize) {
        ProcessHeapStatisticsUpdater::increase_total_allocated_space(bytes);
    }

    #[inline]
    pub unsafe fn allocated_size_decreased(&self, bytes: usize) {
        ProcessHeapStatisticsUpdater::decrease_total_allocated_space(bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverImplVtable {
    pub allocated_object_size_increased: unsafe fn(*mut AllocationObserverImpl, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut AllocationObserverImpl, usize),
    pub reset_allocated_object_size: unsafe fn(*mut AllocationObserverImpl, usize),
    pub allocated_size_increased: unsafe fn(*mut AllocationObserverImpl, usize),
    pub allocated_size_decreased: unsafe fn(*mut AllocationObserverImpl, usize),
}

impl AllocationObserverImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StatsCollectorAllocationObserver::new(), object_size_changes_since_last_reset: 0 };
        this.vptr = Ptr::new(rt::table!(ALLOCATION_OBSERVER_IMPL_VTABLE));
        this
    }
}

pub static ALLOCATION_OBSERVER_IMPL_VTABLE: rt::Const<(rt::VTable<AllocationObserverImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocationObserverImplVtable {
            allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
            allocated_object_size_decreased: |p0, p1| unsafe { (*p0).allocated_object_size_decreased(p1) },
            reset_allocated_object_size: |p0, p1| unsafe { (*p0).reset_allocated_object_size(p1) },
            allocated_size_increased: |p0, p1| unsafe { (*p0).allocated_size_increased(p1) },
            allocated_size_decreased: |p0, p1| unsafe { (*p0).allocated_size_decreased(p1) },
        },
    },));

impl ProcessHeapStatisticsUpdater {
    /// For cppgc::ProcessHeapStatistics
    #[inline]
    pub unsafe fn increase_total_allocated_object_size(delta: usize) {
        TOTAL_ALLOCATED_OBJECT_SIZE.p().fetch_add(delta, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn decrease_total_allocated_object_size(delta: usize) {
        TOTAL_ALLOCATED_OBJECT_SIZE.p().fetch_sub(delta, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn increase_total_allocated_space(delta: usize) {
        TOTAL_ALLOCATED_SPACE.p().fetch_add(delta, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn decrease_total_allocated_space(delta: usize) {
        TOTAL_ALLOCATED_SPACE.p().fetch_sub(delta, MEMORY_ORDER_RELAXED);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub static TOTAL_ALLOCATED_SPACE: rt::Global<atomic<usize, __atomic_base<usize>>> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
pub static TOTAL_ALLOCATED_OBJECT_SIZE: rt::Global<atomic<usize, __atomic_base<usize>>> = rt::Global::zeroed();
