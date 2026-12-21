// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-growing.cc, src/heap/cppgc-internal/heap-growing.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapResourceConstraints, HeapSweepingType};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::copies::lib::memory::make_unique_heap_growing_impl;
use crate::src::heap::base::incremental_marking_schedule::ESTIMATED_MARKING_TIME_STATIC;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::globals::{MB, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollectorAllocationObserver};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};
use rt::{Place as _, Ptr, Text as _};

/// Growing strategy that invokes garbage collection using GarbageCollector based
/// on allocation statistics provided by StatsCollector and ResourceConstraints.
///
/// Implements a fixed-ratio growing strategy with an initial heap size that the
/// GC can ignore to avoid excessive GCs for smaller heaps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGrowing {
    pub impl_: unique_ptr<HeapGrowingImpl, default_delete<HeapGrowingImpl>>,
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
    unsafe fn destroy(this: *mut HeapGrowing) { HeapGrowing::destroy(&*this) }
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
    pub collector: Ptr<GarbageCollector>,
    pub stats_collector: Ptr<StatsCollector>,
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

rt::derives!(HeapGrowingImpl, base: StatsCollectorAllocationObserver);

impl HeapGrowingImpl {
    /// Only trigger GC on growing.
    #[inline]
    pub unsafe fn allocated_object_size_decreased(&self, p1: usize) {}

    #[inline]
    pub unsafe fn limit_for_atomic_gc(&self) -> usize { self.limit_for_atomic_gc }

    #[inline]
    pub unsafe fn limit_for_incremental_gc(&self) -> usize { self.limit_for_incremental_gc }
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
    type_info: ptr::null(),
    slots: HeapGrowingImplVtable {
        allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
        allocated_object_size_decreased: |p0, p1| unsafe { (*p0).allocated_object_size_decreased(p1) },
        reset_allocated_object_size: |p0, p1| unsafe { (*p0).reset_allocated_object_size(p1) },
        allocated_size_increased: |p0, p1| unsafe {
            Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_increased(p1)
        },
        allocated_size_decreased: |p0, p1| unsafe {
            Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_decreased(p1)
        },
    },
},));

impl HeapGrowingImpl {
    pub unsafe fn construct(
        &self,
        collector: Ptr<GarbageCollector>,
        stats_collector: Ptr<StatsCollector>,
        constraints: HeapResourceConstraints,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
    ) {
        *self.p().cast::<StatsCollectorAllocationObserver>().m() = StatsCollectorAllocationObserver::new();
        self.m().vptr = Ptr::new(rt::table!(HEAP_GROWING_IMPL_VTABLE));
        self.m().collector = collector;
        self.m().stats_collector = stats_collector;
        self.m().initial_heap_size = 1 * MB;
        self.m().limit_for_atomic_gc = 0;
        self.m().limit_for_incremental_gc = 0;
        self.m().gc_task_handle = SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 });
        self.m().disabled_for_testing = false;
        self.m().marking_support = marking_support;
        self.m().sweeping_support = sweeping_support;
        if constraints.initial_heap_size_bytes > 0 {
            self.m().initial_heap_size = constraints.initial_heap_size_bytes;
        }
        let no_allocated_bytes: usize = 0;
        self.configure_limit(no_allocated_bytes);
        stats_collector.register_observer(self.p().cast());
    }

    pub unsafe fn destroy(&self) {
        self.stats_collector.unregister_observer(self.p().cast());
        self.gc_task_handle.destroy();
    }

    pub unsafe fn allocated_object_size_increased(&self, p1: usize) {
        if self.disabled_for_testing {
            return;
        }
        let allocated_object_size = self.stats_collector.allocated_object_size();
        if allocated_object_size > self.limit_for_atomic_gc {
            self.collector.collect_garbage(GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: self.sweeping_support,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            });
        } else if allocated_object_size > self.limit_for_incremental_gc {
            if matches!(self.marking_support, HeapMarkingType::Atomic) {
                return;
            }
            self.collector.start_incremental_garbage_collection(GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: self.marking_support,
                sweeping_type: self.sweeping_support,
                free_memory_handling: FreeMemoryHandling::RetainMemory,
                is_forced_gc: IsForcedGC::NotForced,
            });
        }
    }

    pub unsafe fn reset_allocated_object_size(&self, allocated_object_size: usize) {
        self.configure_limit(allocated_object_size);
    }

    pub unsafe fn configure_limit(&self, allocated_object_size: usize) {
        let size = allocated_object_size.max(self.initial_heap_size);
        self.m().limit_for_atomic_gc = rt::f64_to_usize(size as f64 * HeapGrowing::GROWING_FACTOR)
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
            ESTIMATED_MARKING_TIME_STATIC.p().in_milliseconds_f()
                * self.stats_collector.get_recent_allocation_speed_in_bytes_per_ms(),
        ));
        let limit_incremental_gc_based_on_allocation_rate =
            self.limit_for_atomic_gc.wrapping_sub(estimated_bytes_allocated_during_incremental_gc);
        let maximum_limit_incremental_gc: usize = rt::f64_to_usize(
            size as f64 + self.limit_for_atomic_gc.wrapping_sub(size) as f64 * MAXIMUM_LIMIT_RATIO_FOR_INCREMENTAL_GC,
        );
        let minimum_limit_incremental_gc: usize = rt::f64_to_usize(
            size as f64 + self.limit_for_atomic_gc.wrapping_sub(size) as f64 * MINIMUM_LIMIT_RATIO_FOR_INCREMENTAL_GC,
        );
        self.m().limit_for_incremental_gc = minimum_limit_incremental_gc
            .max(maximum_limit_incremental_gc.min(limit_incremental_gc_based_on_allocation_rate));
    }

    pub unsafe fn disable_for_testing(&self) { self.m().disabled_for_testing = true; }
}

impl HeapGrowing {
    pub unsafe fn construct(
        &self,
        collector: Ptr<GarbageCollector>,
        stats_collector: Ptr<StatsCollector>,
        constraints: HeapResourceConstraints,
        marking_support: HeapMarkingType,
        sweeping_support: HeapSweepingType,
    ) {
        self.m().impl_ =
            make_unique_heap_growing_impl(collector, stats_collector, constraints, marking_support, sweeping_support);
    }

    pub unsafe fn destroy(&self) { self.impl_.destroy::<(), (), (), ()>(); }

    pub unsafe fn limit_for_atomic_gc(&self) -> usize { self.impl_.limit_for_atomic_gc() }

    pub unsafe fn limit_for_incremental_gc(&self) -> usize { self.impl_.limit_for_incremental_gc() }

    pub unsafe fn disable_for_testing(&self) { self.impl_.disable_for_testing(); }
}
