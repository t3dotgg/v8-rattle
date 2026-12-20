// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-growing.cc, src/heap/cppgc-internal/heap-growing.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapResourceConstraints, HeapSweepingType};
use crate::lib::memory::UniquePtrHeapGrowingImpl;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::memory::make_unique_heap_growing_impl;
use crate::src::heap::base::incremental_marking_schedule::ESTIMATED_MARKING_TIME_STATIC;
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollectorVtable};
use crate::src::heap::cppgc_internal::globals::{MB, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollectorAllocationObserver};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};

/// Growing strategy that invokes garbage collection using GarbageCollector based
/// on allocation statistics provided by StatsCollector and ResourceConstraints.
///
/// Implements a fixed-ratio growing strategy with an initial heap size that the
/// GC can ignore to avoid excessive GCs for smaller heaps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowing {
    pub impl_: UniquePtrHeapGrowingImpl,
}

impl HeapGrowing {
    /// Constant growing factor for growing the heap limit.
    pub const GROWING_FACTOR: f64 = 1.5;

    /// For smaller heaps, allow allocating at least LAB in each regular space
    /// before triggering GC again.
    pub const MIN_LIMIT_INCREASE: usize = PAGE_SIZE * RawHeap::NUMBER_OF_REGULAR_SPACES;
}

impl rt::Destroy for HeapGrowing {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapGrowing) { HeapGrowing::destroy(this) }
}

/// Minimum ratio between limit for incremental GC and limit for atomic GC
/// (to guarantee that limits are not to close to each other).
pub const MAXIMUM_LIMIT_RATIO_FOR_INCREMENTAL_GC: f64 = 0.9;

/// Minimum ratio between limit for incremental GC and limit for atomic GC
/// (to guarantee that limit is not too close to current allocated size).
pub const MINIMUM_LIMIT_RATIO_FOR_INCREMENTAL_GC: f64 = 0.5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingImpl {
    pub base: StatsCollectorAllocationObserver,
    pub collector: *mut GarbageCollector,
    pub stats_collector: *mut StatsCollector,
    /// Allow 1 MB heap by default;
    pub initial_heap_size: usize,
    /// See configure_limit().
    pub limit_for_atomic_gc: usize,
    /// See configure_limit().
    pub limit_for_incremental_gc: usize,
    pub gc_task_handle: SingleThreadedHandle,
    pub disabled_for_testing: bool,
    pub marking_support: HeapMarkingType,
    pub sweeping_support: HeapSweepingType,
}

impl HeapGrowingImpl {
    /// Only trigger GC on growing.
    #[inline]
    pub unsafe fn allocated_object_size_decreased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn limit_for_atomic_gc(this: *const Self) -> usize { (*this).limit_for_atomic_gc }

    #[inline]
    pub unsafe fn limit_for_incremental_gc(this: *const Self) -> usize { (*this).limit_for_incremental_gc }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowingImplVtable {
    pub allocated_object_size_increased: unsafe fn(*mut HeapGrowingImpl, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut HeapGrowingImpl, usize),
    pub reset_allocated_object_size: unsafe fn(*mut HeapGrowingImpl, usize),
    pub allocated_size_increased: unsafe fn(*mut HeapGrowingImpl, usize),
    pub allocated_size_decreased: unsafe fn(*mut HeapGrowingImpl, usize),
}

pub static HEAP_GROWING_IMPL_VTABLE: rt::Const<(rt::VTable<HeapGrowingImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapGrowingImplVtable {
        allocated_object_size_increased: HeapGrowingImpl::allocated_object_size_increased,
        allocated_object_size_decreased: HeapGrowingImpl::allocated_object_size_decreased,
        reset_allocated_object_size: HeapGrowingImpl::reset_allocated_object_size,
        allocated_size_increased: |p0, p1| unsafe {
            StatsCollectorAllocationObserver::allocated_size_increased(p0 as *mut StatsCollectorAllocationObserver, p1)
        },
        allocated_size_decreased: |p0, p1| unsafe {
            StatsCollectorAllocationObserver::allocated_size_decreased(p0 as *mut StatsCollectorAllocationObserver, p1)
        },
    },
},));

impl HeapGrowingImpl {
    pub unsafe fn construct(
        this: *mut Self,
        collector: *mut GarbageCollector,
        stats_collector: *mut StatsCollector,
        constraints: HeapResourceConstraints,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
    ) {
        *(this as *mut StatsCollectorAllocationObserver) = StatsCollectorAllocationObserver::new();
        (*this).base.vptr = &raw const HEAP_GROWING_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).collector = collector;
        (*this).stats_collector = stats_collector;
        (*this).initial_heap_size = 1 * MB;
        (*this).limit_for_atomic_gc = 0;
        (*this).limit_for_incremental_gc = 0;
        (*this).gc_task_handle = SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 });
        (*this).disabled_for_testing = false;
        (*this).marking_support = marking_support;
        (*this).sweeping_support = sweeping_support;
        if constraints.initial_heap_size_bytes > 0 {
            (*this).initial_heap_size = constraints.initial_heap_size_bytes;
        }
        let no_allocated_bytes: usize = 0;
        Self::configure_limit(this, no_allocated_bytes);
        StatsCollector::register_observer(stats_collector, this as *mut StatsCollectorAllocationObserver);
    }

    pub unsafe fn destroy(this: *mut Self) {
        StatsCollector::unregister_observer((*this).stats_collector, this as *mut StatsCollectorAllocationObserver);
        SingleThreadedHandle::destroy(&raw mut (*this).gc_task_handle);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for HeapGrowingImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { HeapGrowingImpl::destroy(this) }
}

impl HeapGrowingImpl {
    pub unsafe fn allocated_object_size_increased(this: *mut Self, p1: usize) {
        if (*this).disabled_for_testing {
            return;
        }
        let allocated_object_size = StatsCollector::allocated_object_size((*this).stats_collector);
        if allocated_object_size > (*this).limit_for_atomic_gc {
            ((**((*this).collector as *const *const GarbageCollectorVtable)).collect_garbage)(
                (*this).collector,
                GCConfig {
                    collection_type: CollectionType::Major,
                    stack_state: EmbedderStackState::MayContainHeapPointers,
                    marking_type: HeapMarkingType::Atomic,
                    sweeping_type: (*this).sweeping_support,
                    free_memory_handling: FreeMemoryHandling::RetainMemory,
                    is_forced_gc: IsForcedGC::NotForced,
                },
            );
        } else if allocated_object_size > (*this).limit_for_incremental_gc {
            if matches!((*this).marking_support, HeapMarkingType::Atomic) {
                return;
            }
            ((**((*this).collector as *const *const GarbageCollectorVtable)).start_incremental_garbage_collection)(
                (*this).collector,
                GCConfig {
                    collection_type: CollectionType::Major,
                    stack_state: EmbedderStackState::MayContainHeapPointers,
                    marking_type: (*this).marking_support,
                    sweeping_type: (*this).sweeping_support,
                    free_memory_handling: FreeMemoryHandling::RetainMemory,
                    is_forced_gc: IsForcedGC::NotForced,
                },
            );
        }
    }

    pub unsafe fn reset_allocated_object_size(this: *mut Self, allocated_object_size: usize) {
        Self::configure_limit(this, allocated_object_size);
    }

    pub unsafe fn configure_limit(this: *mut Self, allocated_object_size: usize) {
        let size = allocated_object_size.max((*this).initial_heap_size);
        (*this).limit_for_atomic_gc = rt::f64_to_usize(size as f64 * HeapGrowing::GROWING_FACTOR)
            .max(size.wrapping_add(HeapGrowing::MIN_LIMIT_INCREASE));
        // Estimate when to start incremental GC based on current allocation speed.
        // Ideally we start incremental GC such that it is ready to finalize no
        // later than when we reach |limit_for_atomic_gc|. However, we need to cap
        // |limit_for_incremental_gc| within a range to prevent:
        // 1) |limit_for_incremental_gc| being too close to |limit_for_atomic_gc|
        //    such that incremental gc gets nothing done before reaching
        //    |limit_for_atomic_gc| (in case where the allocation rate is very low).
        // 2) |limit_for_incremental_gc| being too close to |size| such that GC is
        //    essentially always running and write barriers are always active (in
        //    case allocation rate is very high).
        let estimated_bytes_allocated_during_incremental_gc: usize = rt::f64_to_usize(rt::math::ceil(
            TimeDelta::in_milliseconds_f(ESTIMATED_MARKING_TIME_STATIC.p())
                * StatsCollector::get_recent_allocation_speed_in_bytes_per_ms((*this).stats_collector),
        ));
        let limit_incremental_gc_based_on_allocation_rate =
            (*this).limit_for_atomic_gc.wrapping_sub(estimated_bytes_allocated_during_incremental_gc);
        let maximum_limit_incremental_gc: usize = rt::f64_to_usize(
            size as f64
                + (*this).limit_for_atomic_gc.wrapping_sub(size) as f64 * MAXIMUM_LIMIT_RATIO_FOR_INCREMENTAL_GC,
        );
        let minimum_limit_incremental_gc: usize = rt::f64_to_usize(
            size as f64
                + (*this).limit_for_atomic_gc.wrapping_sub(size) as f64 * MINIMUM_LIMIT_RATIO_FOR_INCREMENTAL_GC,
        );
        (*this).limit_for_incremental_gc = minimum_limit_incremental_gc
            .max(maximum_limit_incremental_gc.min(limit_incremental_gc_based_on_allocation_rate));
    }

    pub unsafe fn disable_for_testing(this: *mut Self) { (*this).disabled_for_testing = true; }
}

impl HeapGrowing {
    pub unsafe fn construct(
        this: *mut Self,
        collector: *mut GarbageCollector,
        stats_collector: *mut StatsCollector,
        constraints: HeapResourceConstraints,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
    ) {
        (*this).impl_ =
            make_unique_heap_growing_impl(collector, stats_collector, constraints, marking_support, sweeping_support);
    }

    pub unsafe fn destroy(this: *mut Self) { UniquePtrHeapGrowingImpl::destroy_2::<()>(&raw mut (*this).impl_); }

    pub unsafe fn limit_for_atomic_gc(this: *const Self) -> usize {
        HeapGrowingImpl::limit_for_atomic_gc((*this).impl_.arrow())
    }

    pub unsafe fn limit_for_incremental_gc(this: *const Self) -> usize {
        HeapGrowingImpl::limit_for_incremental_gc((*this).impl_.arrow())
    }

    pub unsafe fn disable_for_testing(this: *mut Self) { HeapGrowingImpl::disable_for_testing((*this).impl_.arrow()); }
}
