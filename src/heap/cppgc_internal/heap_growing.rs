// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-growing.cc, src/heap/cppgc-internal/heap-growing.h

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::heap::{Heap_MarkingType, Heap_ResourceConstraints, Heap_SweepingType, heap_marking_type};
use crate::lib::__memory::unique_ptr::unique_ptr_HeapGrowingImpl;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_HeapGrowingImpl_0;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule_kEstimatedMarkingTime_;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollector_vtable};
use crate::src::heap::cppgc_internal::globals::{kMB, kPageSize};
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollector_AllocationObserver};
use crate::src::heap::cppgc_internal::task_handle::{SingleThreadedHandle, SingleThreadedHandle_NonEmptyTag};

/// Minimum ratio between limit for incremental GC and limit for atomic GC
/// (to guarantee that limits are not to close to each other).
pub const kMaximumLimitRatioForIncrementalGC: f64 = 0.9;

/// Minimum ratio between limit for incremental GC and limit for atomic GC
/// (to guarantee that limit is not too close to current allocated size).
pub const kMinimumLimitRatioForIncrementalGC: f64 = 0.5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowing_HeapGrowingImpl_vtable {
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut HeapGrowing_HeapGrowingImpl, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut HeapGrowing_HeapGrowingImpl, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut HeapGrowing_HeapGrowingImpl, usize),
    pub AllocatedSizeIncreased: unsafe fn(*mut HeapGrowing_HeapGrowingImpl, usize),
    pub AllocatedSizeDecreased: unsafe fn(*mut HeapGrowing_HeapGrowingImpl, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowing_HeapGrowingImpl {
    pub base: StatsCollector_AllocationObserver,
    pub collector_: *mut GarbageCollector,
    pub stats_collector_: *mut StatsCollector,
    /// Allow 1 MB heap by default;
    pub initial_heap_size_: usize,
    /// See ConfigureLimit().
    pub limit_for_atomic_gc_: usize,
    /// See ConfigureLimit().
    pub limit_for_incremental_gc_: usize,
    pub gc_task_handle_: SingleThreadedHandle,
    pub disabled_for_testing_: bool,
    pub marking_support_: Heap_MarkingType,
    pub sweeping_support_: Heap_SweepingType,
}

pub static HeapGrowing_HeapGrowingImpl_VTABLE: rt::Const<(rt::VTable<HeapGrowing_HeapGrowingImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapGrowing_HeapGrowingImpl_vtable {
            AllocatedObjectSizeIncreased: HeapGrowing_HeapGrowingImpl::AllocatedObjectSizeIncreased,
            AllocatedObjectSizeDecreased: HeapGrowing_HeapGrowingImpl::AllocatedObjectSizeDecreased,
            ResetAllocatedObjectSize: HeapGrowing_HeapGrowingImpl::ResetAllocatedObjectSize,
            AllocatedSizeIncreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeIncreased(
                    p0 as *mut StatsCollector_AllocationObserver,
                    p1,
                )
            },
            AllocatedSizeDecreased: |p0, p1| unsafe {
                StatsCollector_AllocationObserver::AllocatedSizeDecreased(
                    p0 as *mut StatsCollector_AllocationObserver,
                    p1,
                )
            },
        },
    },));

impl HeapGrowing_HeapGrowingImpl {
    /// Only trigger GC on growing.
    #[inline]
    pub unsafe fn AllocatedObjectSizeDecreased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn limit_for_atomic_gc(this: *const Self) -> usize { (*this).limit_for_atomic_gc_ }

    #[inline]
    pub unsafe fn limit_for_incremental_gc(this: *const Self) -> usize { (*this).limit_for_incremental_gc_ }

    pub unsafe fn ctor(
        this: *mut Self,
        collector: *mut GarbageCollector,
        stats_collector: *mut StatsCollector,
        constraints: Heap_ResourceConstraints,
        marking_support: Heap_MarkingType,
        sweeping_support: Heap_SweepingType,
    ) {
        *(this as *mut StatsCollector_AllocationObserver) = StatsCollector_AllocationObserver::new();
        (*this).base.vptr = &raw const HeapGrowing_HeapGrowingImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector_ = collector;
        (*this).stats_collector_ = stats_collector;
        (*this).initial_heap_size_ = 1 * kMB;
        (*this).limit_for_atomic_gc_ = 0;
        (*this).limit_for_incremental_gc_ = 0;
        (*this).gc_task_handle_ = SingleThreadedHandle::new_NonEmptyTag(SingleThreadedHandle_NonEmptyTag { _empty: 0 });
        (*this).disabled_for_testing_ = false;
        (*this).marking_support_ = marking_support;
        (*this).sweeping_support_ = sweeping_support;
        if constraints.initial_heap_size_bytes > 0 {
            (*this).initial_heap_size_ = constraints.initial_heap_size_bytes;
        }
        let kNoAllocatedBytes: usize = 0;
        Self::ConfigureLimit(this, kNoAllocatedBytes);
        StatsCollector::RegisterObserver(stats_collector, this as *mut StatsCollector_AllocationObserver);
    }

    pub unsafe fn dtor(this: *mut Self) {
        StatsCollector::UnregisterObserver((*this).stats_collector_, this as *mut StatsCollector_AllocationObserver);
        SingleThreadedHandle::dtor(&raw mut (*this).gc_task_handle_);
    }

    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, p1: usize) {
        if (*this).disabled_for_testing_ {
            return;
        }
        let allocated_object_size = StatsCollector::allocated_object_size((*this).stats_collector_);
        if allocated_object_size > (*this).limit_for_atomic_gc_ {
            ((**((*this).collector_ as *const *const GarbageCollector_vtable)).CollectGarbage)(
                (*this).collector_,
                GCConfig {
                    collection_type: collection_type::kMajor,
                    stack_state: embedder_stack_state::kMayContainHeapPointers,
                    marking_type: heap_marking_type::kAtomic,
                    sweeping_type: (*this).sweeping_support_,
                    free_memory_handling: free_memory_handling::kRetainMemory,
                    is_forced_gc: marking_config_is_forced_gc::kNotForced,
                },
            );
        } else if allocated_object_size > (*this).limit_for_incremental_gc_ {
            if (*this).marking_support_ == heap_marking_type::kAtomic {
                return;
            }
            ((**((*this).collector_ as *const *const GarbageCollector_vtable)).StartIncrementalGarbageCollection)(
                (*this).collector_,
                GCConfig {
                    collection_type: collection_type::kMajor,
                    stack_state: embedder_stack_state::kMayContainHeapPointers,
                    marking_type: (*this).marking_support_,
                    sweeping_type: (*this).sweeping_support_,
                    free_memory_handling: free_memory_handling::kRetainMemory,
                    is_forced_gc: marking_config_is_forced_gc::kNotForced,
                },
            );
        }
    }

    pub unsafe fn ResetAllocatedObjectSize(this: *mut Self, allocated_object_size: usize) {
        Self::ConfigureLimit(this, allocated_object_size);
    }

    pub unsafe fn ConfigureLimit(this: *mut Self, allocated_object_size: usize) {
        let size = allocated_object_size.max((*this).initial_heap_size_);
        (*this).limit_for_atomic_gc_ = rt::f64_to_usize(size as f64 * HeapGrowing::kGrowingFactor)
            .max(size.wrapping_add(HeapGrowing::kMinLimitIncrease));
        // Estimate when to start incremental GC based on current allocation speed.
        // Ideally we start incremental GC such that it is ready to finalize no
        // later than when we reach |limit_for_atomic_gc_|. However, we need to cap
        // |limit_for_incremental_gc_| within a range to prevent:
        // 1) |limit_for_incremental_gc_| being too close to |limit_for_atomic_gc_|
        //    such that incremental gc gets nothing done before reaching
        //    |limit_for_atomic_gc_| (in case where the allocation rate is very low).
        // 2) |limit_for_incremental_gc_| being too close to |size| such that GC is
        //    essentially always running and write barriers are always active (in
        //    case allocation rate is very high).
        let estimated_bytes_allocated_during_incremental_gc: usize = rt::f64_to_usize(rt::math::ceil(
            TimeDelta::InMillisecondsF(IncrementalMarkingSchedule_kEstimatedMarkingTime_.p())
                * StatsCollector::GetRecentAllocationSpeedInBytesPerMs((*this).stats_collector_),
        ));
        let limit_incremental_gc_based_on_allocation_rate =
            (*this).limit_for_atomic_gc_.wrapping_sub(estimated_bytes_allocated_during_incremental_gc);
        let maximum_limit_incremental_gc: usize = rt::f64_to_usize(
            size as f64 + (*this).limit_for_atomic_gc_.wrapping_sub(size) as f64 * kMaximumLimitRatioForIncrementalGC,
        );
        let minimum_limit_incremental_gc: usize = rt::f64_to_usize(
            size as f64 + (*this).limit_for_atomic_gc_.wrapping_sub(size) as f64 * kMinimumLimitRatioForIncrementalGC,
        );
        (*this).limit_for_incremental_gc_ = minimum_limit_incremental_gc
            .max(maximum_limit_incremental_gc.min(limit_incremental_gc_based_on_allocation_rate));
    }

    pub unsafe fn DisableForTesting(this: *mut Self) { (*this).disabled_for_testing_ = true; }
}

impl HeapGrowing {
    pub unsafe fn ctor(
        this: *mut Self,
        collector: *mut GarbageCollector,
        stats_collector: *mut StatsCollector,
        constraints: Heap_ResourceConstraints,
        marking_support: Heap_MarkingType,
        sweeping_support: Heap_SweepingType,
    ) {
        (*this).impl_ =
            make_unique_HeapGrowingImpl_0(collector, stats_collector, constraints, marking_support, sweeping_support);
    }

    pub unsafe fn dtor(this: *mut Self) { unique_ptr_HeapGrowingImpl::__Cr_dtor_fe871(&raw mut (*this).impl_); }

    pub unsafe fn limit_for_atomic_gc(this: *const Self) -> usize {
        HeapGrowing_HeapGrowingImpl::limit_for_atomic_gc((*this).impl_.op_arrow())
    }

    pub unsafe fn limit_for_incremental_gc(this: *const Self) -> usize {
        HeapGrowing_HeapGrowingImpl::limit_for_incremental_gc((*this).impl_.op_arrow())
    }

    pub unsafe fn DisableForTesting(this: *mut Self) {
        HeapGrowing_HeapGrowingImpl::DisableForTesting((*this).impl_.op_arrow());
    }
}

/// Growing strategy that invokes garbage collection using GarbageCollector based
/// on allocation statistics provided by StatsCollector and ResourceConstraints.
///
/// Implements a fixed-ratio growing strategy with an initial heap size that the
/// GC can ignore to avoid excessive GCs for smaller heaps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowing {
    pub impl_: unique_ptr_HeapGrowingImpl,
}

impl rt::Destroy for HeapGrowing {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapGrowing) { HeapGrowing::dtor(this) }
}

impl HeapGrowing {
    /// Constant growing factor for growing the heap limit.
    pub const kGrowingFactor: f64 = 1.5;

    /// For smaller heaps, allow allocating at least LAB in each regular space
    /// before triggering GC again.
    pub const kMinLimitIncrease: usize = kPageSize * RawHeap::kNumberOfRegularSpaces;
}
