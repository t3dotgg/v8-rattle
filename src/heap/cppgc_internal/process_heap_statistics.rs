// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/process-heap-statistics.cc, src/heap/cppgc-internal/process-heap-statistics.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;

pub static ProcessHeapStatistics_total_allocated_space_: rt::Global<
    __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
> = rt::Global::zeroed();

pub static ProcessHeapStatistics_total_allocated_object_size_: rt::Global<
    __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
> = rt::Global::zeroed();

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
pub struct ProcessHeapStatisticsUpdater_AllocationObserverImpl_vtable {
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut ProcessHeapStatisticsUpdater_AllocationObserverImpl, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut ProcessHeapStatisticsUpdater_AllocationObserverImpl, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut ProcessHeapStatisticsUpdater_AllocationObserverImpl, usize),
    pub AllocatedSizeIncreased: unsafe fn(*mut ProcessHeapStatisticsUpdater_AllocationObserverImpl, usize),
    pub AllocatedSizeDecreased: unsafe fn(*mut ProcessHeapStatisticsUpdater_AllocationObserverImpl, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessHeapStatisticsUpdater_AllocationObserverImpl {
    pub base: StatsCollector_AllocationObserver,
    pub object_size_changes_since_last_reset_: usize,
}

pub static ProcessHeapStatisticsUpdater_AllocationObserverImpl_VTABLE: rt::Const<(
    rt::VTable<ProcessHeapStatisticsUpdater_AllocationObserverImpl_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProcessHeapStatisticsUpdater_AllocationObserverImpl_vtable {
        AllocatedObjectSizeIncreased: ProcessHeapStatisticsUpdater_AllocationObserverImpl::AllocatedObjectSizeIncreased,
        AllocatedObjectSizeDecreased: ProcessHeapStatisticsUpdater_AllocationObserverImpl::AllocatedObjectSizeDecreased,
        ResetAllocatedObjectSize: ProcessHeapStatisticsUpdater_AllocationObserverImpl::ResetAllocatedObjectSize,
        AllocatedSizeIncreased: ProcessHeapStatisticsUpdater_AllocationObserverImpl::AllocatedSizeIncreased,
        AllocatedSizeDecreased: ProcessHeapStatisticsUpdater_AllocationObserverImpl::AllocatedSizeDecreased,
    },
},));

impl ProcessHeapStatisticsUpdater_AllocationObserverImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: StatsCollector_AllocationObserver::new(), object_size_changes_since_last_reset_: 0 };
        this.base.vptr =
            &raw const ProcessHeapStatisticsUpdater_AllocationObserverImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, bytes: usize) {
        ProcessHeapStatisticsUpdater::IncreaseTotalAllocatedObjectSize(bytes);
        (*this).object_size_changes_since_last_reset_ =
            (*this).object_size_changes_since_last_reset_.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn AllocatedObjectSizeDecreased(this: *mut Self, bytes: usize) {
        ProcessHeapStatisticsUpdater::DecreaseTotalAllocatedObjectSize(bytes);
        (*this).object_size_changes_since_last_reset_ =
            (*this).object_size_changes_since_last_reset_.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn ResetAllocatedObjectSize(this: *mut Self, bytes: usize) {
        ProcessHeapStatisticsUpdater::DecreaseTotalAllocatedObjectSize((*this).object_size_changes_since_last_reset_);
        ProcessHeapStatisticsUpdater::IncreaseTotalAllocatedObjectSize(bytes);
        (*this).object_size_changes_since_last_reset_ = bytes;
    }

    #[inline]
    pub unsafe fn AllocatedSizeIncreased(this: *mut Self, bytes: usize) {
        ProcessHeapStatisticsUpdater::IncreaseTotalAllocatedSpace(bytes);
    }

    #[inline]
    pub unsafe fn AllocatedSizeDecreased(this: *mut Self, bytes: usize) {
        ProcessHeapStatisticsUpdater::DecreaseTotalAllocatedSpace(bytes);
    }
}

impl ProcessHeapStatisticsUpdater {
    /// For cppgc::ProcessHeapStatistics
    #[inline]
    pub unsafe fn IncreaseTotalAllocatedObjectSize(delta: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            ProcessHeapStatistics_total_allocated_object_size_.p() as *mut __Cr___atomic_base_b8bb1<usize>,
            delta,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn DecreaseTotalAllocatedObjectSize(delta: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            ProcessHeapStatistics_total_allocated_object_size_.p() as *mut __Cr___atomic_base_b8bb1<usize>,
            delta,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn IncreaseTotalAllocatedSpace(delta: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            ProcessHeapStatistics_total_allocated_space_.p() as *mut __Cr___atomic_base_b8bb1<usize>,
            delta,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn DecreaseTotalAllocatedSpace(delta: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            ProcessHeapStatistics_total_allocated_space_.p() as *mut __Cr___atomic_base_b8bb1<usize>,
            delta,
            memory_order_relaxed,
        );
    }
}
