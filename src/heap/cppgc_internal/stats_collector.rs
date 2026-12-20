// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/stats-collector.cc, src/heap/cppgc-internal/stats-collector.h

use crate::include::cppgc::heap::{Heap_MarkingType, Heap_SweepingType, heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::platform::Platform;
use crate::lib::__algorithm::remove::remove_e598;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__math::abs::abs_i32;
use crate::src::base::atomicops::{Relaxed_AtomicIncrement_isize, Relaxed_Load_isize};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::__algorithm::find::find_dca0;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_AllocationObserver_ptr_ptr;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_MetricRecorder;
use crate::src::copies::lib::__vector::vector::vector_AllocationObserver_ptr;
use crate::src::heap::cppgc_internal::heap_config::{
    CollectionType, MarkingConfig_IsForcedGC, collection_type, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::metric_recorder::{
    MetricRecorder, MetricRecorder_GCCycle, MetricRecorder_GCCycle_Phases, MetricRecorder_MainThreadIncrementalMark,
    MetricRecorder_MainThreadIncrementalSweep, MetricRecorder_vtable, metric_recorder_gc_cycle_type,
};

impl StatsCollector {
    pub unsafe fn ctor(this: *mut Self, platform: *mut Platform) {
        (*this).allocated_bytes_since_end_of_marking_ = 0;
        (*this).time_of_last_end_of_marking_ = TimeTicks::Now();
        (*this).allocated_bytes_since_safepoint_ = 0;
        (*this).explicitly_freed_bytes_since_safepoint_ = 0;
        (*this).marked_bytes_so_far_ = 0;
        (*this).memory_allocated_bytes_ = 0;
        (*this).memory_freed_bytes_since_end_of_marking_ = 0;
        (*this).discarded_bytes_ = atomic_usize::new_usize(0);
        (*this).allocation_observers_ = vector_AllocationObserver_ptr::new();
        (*this).allocation_observer_deleted_ = false;
        (*this).gc_state_ = stats_collector_garbage_collection_state::kNotRunning;
        StatsCollector_Event::ctor(&raw mut (*this).current_);
        StatsCollector_Event::ctor(&raw mut (*this).previous_);
        (*this).metric_recorder_ = unique_ptr_MetricRecorder::new_default_delete_MetricRecorder_0();
        (*this).platform_ = platform;
    }

    pub unsafe fn RegisterObserver(this: *mut Self, observer: *mut StatsCollector_AllocationObserver) {
        vector_AllocationObserver_ptr::push_back(&raw mut (*this).allocation_observers_, &raw const observer);
    }

    pub unsafe fn UnregisterObserver(this: *mut Self, observer: *mut StatsCollector_AllocationObserver) {
        let it = find_dca0(
            vector_AllocationObserver_ptr::begin(&raw mut (*this).allocation_observers_),
            vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
            &raw const observer,
        );
        *it.op_deref() = std::ptr::null_mut::<StatsCollector_AllocationObserver>();
        (*this).allocation_observer_deleted_ = true;
    }

    pub unsafe fn NotifyAllocation(this: *mut Self, bytes: usize) {
        // The current GC may not have been started. This is ok as recording considers
        // the whole time range between garbage collections.
        (*this).allocated_bytes_since_safepoint_ =
            ((*this).allocated_bytes_since_safepoint_ as usize).wrapping_add(bytes) as isize;
    }

    pub unsafe fn NotifyExplicitFree(this: *mut Self, bytes: usize) {
        // See IncreaseAllocatedObjectSize for lifetime of the counter.
        (*this).explicitly_freed_bytes_since_safepoint_ =
            ((*this).explicitly_freed_bytes_since_safepoint_ as usize).wrapping_add(bytes) as isize;
    }

    pub unsafe fn NotifySafePointForConservativeCollection(this: *mut Self) {
        if abs_i32(
            (*this).allocated_bytes_since_safepoint_.wrapping_sub((*this).explicitly_freed_bytes_since_safepoint_),
        ) >= Self::kAllocationThresholdBytes as isize
        {
            Self::AllocatedObjectSizeSafepointImpl(this);
        }
    }

    pub unsafe fn NotifySafePointForTesting(this: *mut Self) { Self::AllocatedObjectSizeSafepointImpl(this); }

    pub unsafe fn AllocatedObjectSizeSafepointImpl(this: *mut Self) {
        (*this).allocated_bytes_since_end_of_marking_ = (*this).allocated_bytes_since_end_of_marking_.wrapping_add(
            (*this).allocated_bytes_since_safepoint_.wrapping_sub((*this).explicitly_freed_bytes_since_safepoint_),
        );
        // Save the epoch to avoid clearing counters when a GC happened, see below.
        let saved_epoch = (*this).current_.epoch;
        // These observer methods may start or finalize GC. In case they trigger a
        // final GC pause, the delta counters are reset there and the following
        // observer calls are called with '0' updates.
        Self::internal_ForAllAllocationObservers_Lambda_Lambda_406_2a83a(
            this,
            StatsCollector_AllocatedObjectSizeSafepointImpl_Lambda { this_: this },
        );
        // Only clear the counters when no garbage collection happened. In case of a
        // garbage collection in the callbacks, the counters have been cleared by
        // `NotifyMarkingFinished()`. In addition, atomic sweeping may have already
        // allocated new memory which would be dropped from accounting in case
        // of clearing here.
        if saved_epoch == (*this).current_.epoch {
            (*this).allocated_bytes_since_safepoint_ = 0;
            (*this).explicitly_freed_bytes_since_safepoint_ = 0;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_AllocatedObjectSizeSafepointImpl_Lambda {
    pub this_: *mut StatsCollector,
}

impl StatsCollector_AllocatedObjectSizeSafepointImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollector_AllocationObserver) {
        // Recompute delta here so that a GC finalization is able to clear the
        // delta for other observer calls.
        let delta: isize = (*(*this).this_)
            .allocated_bytes_since_safepoint_
            .wrapping_sub((*(*this).this_).explicitly_freed_bytes_since_safepoint_);
        if delta < 0 {
            ((**(observer as *const *const StatsCollector_AllocationObserver_vtable)).AllocatedObjectSizeDecreased)(
                observer,
                delta.wrapping_neg() as usize,
            );
        } else {
            ((**(observer as *const *const StatsCollector_AllocationObserver_vtable)).AllocatedObjectSizeIncreased)(
                observer,
                delta as usize,
            );
        }
    }
}

impl StatsCollector_Event {
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).scope_data as *mut TimeDelta, 6usize, |e_1| *e_1 = TimeDelta::new());
        (*this).concurrent_scope_data = [0, 0, 0];
        (*this).epoch = usize::MAX;
        (*this).collection_type = collection_type::kMajor;
        (*this).marking_type = heap_marking_type::kAtomic;
        (*this).sweeping_type = heap_sweeping_type::kAtomic;
        (*this).is_forced_gc = marking_config_is_forced_gc::kNotForced;
        (*this).marked_bytes = 0;
        (*this).object_size_before_sweep_bytes = usize::MAX;
        (*this).memory_size_before_sweep_bytes = usize::MAX;
        (*this).epoch = __atomic_base_usize_1::fetch_add(
            StatsCollector_Event_ctor_epoch_counter.p() as *mut __atomic_base_usize_1,
            1,
            memory_order_seq_cst,
        );
    }
}

pub static StatsCollector_Event_ctor_epoch_counter: rt::Global<atomic_usize> = rt::Global::zeroed();

impl StatsCollector {
    pub unsafe fn NotifyUnmarkingStarted(this: *mut Self, collection_type: CollectionType) {
        (*this).gc_state_ = stats_collector_garbage_collection_state::kUnmarking;
    }

    pub unsafe fn NotifyMarkingStarted(
        this: *mut Self,
        collection_type: CollectionType,
        marking_type: Heap_MarkingType,
        is_forced_gc: MarkingConfig_IsForcedGC,
    ) {
        (*this).current_.collection_type = collection_type;
        (*this).current_.is_forced_gc = is_forced_gc;
        (*this).current_.marking_type = marking_type;
        (*this).gc_state_ = stats_collector_garbage_collection_state::kMarking;
    }

    pub unsafe fn NotifyMarkingCompleted(this: *mut Self, marked_bytes: usize) {
        (*this).gc_state_ = stats_collector_garbage_collection_state::kSweeping;
        (*this).current_.marked_bytes = marked_bytes;
        (*this).current_.object_size_before_sweep_bytes = (*this)
            .marked_bytes_so_far_
            .wrapping_add((*this).allocated_bytes_since_end_of_marking_ as usize)
            .wrapping_add((*this).allocated_bytes_since_safepoint_ as usize)
            .wrapping_sub((*this).explicitly_freed_bytes_since_safepoint_ as usize);
        (*this).allocated_bytes_since_safepoint_ = 0;
        (*this).explicitly_freed_bytes_since_safepoint_ = 0;
        if (*this).current_.collection_type == collection_type::kMajor {
            (*this).marked_bytes_so_far_ = 0;
        }
        (*this).marked_bytes_so_far_ = (*this).marked_bytes_so_far_.wrapping_add(marked_bytes);
        (*this).memory_allocated_bytes_ =
            (*this).memory_allocated_bytes_.wrapping_sub((*this).memory_freed_bytes_since_end_of_marking_);
        (*this).current_.memory_size_before_sweep_bytes = (*this).memory_allocated_bytes_ as usize;
        (*this).memory_freed_bytes_since_end_of_marking_ = 0;
        Self::internal_ForAllAllocationObservers_Lambda_Lambda_406_ec4df(
            this,
            StatsCollector_NotifyMarkingCompleted_Lambda { this_: this },
        );
        // HeapGrowing would use the below fields to estimate allocation rate during
        // execution of ResetAllocatedObjectSize.
        (*this).allocated_bytes_since_end_of_marking_ = 0;
        (*this).time_of_last_end_of_marking_ = TimeTicks::Now();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_NotifyMarkingCompleted_Lambda {
    pub this_: *mut StatsCollector,
}

impl StatsCollector_NotifyMarkingCompleted_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollector_AllocationObserver) {
        ((**(observer as *const *const StatsCollector_AllocationObserver_vtable)).ResetAllocatedObjectSize)(
            observer,
            (*(*this).this_).marked_bytes_so_far_,
        );
    }
}

impl StatsCollector {
    pub unsafe fn GetRecentAllocationSpeedInBytesPerMs(this: *const Self) -> f64 {
        let current_time = TimeTicks::Now();
        if (*this).time_of_last_end_of_marking_.base.op_eq(current_time.base) {
            return 0.0;
        }
        (*this).allocated_bytes_since_end_of_marking_ as f64
            / TimeDelta::InMillisecondsF(&current_time.base.op_sub_TimeTicks((*this).time_of_last_end_of_marking_))
    }
}

pub unsafe fn SumPhases(phases: *const MetricRecorder_GCCycle_Phases) -> isize {
    (*phases)
        .base
        .mark_duration_us
        .wrapping_add((*phases).weak_duration_us)
        .wrapping_add((*phases).compact_duration_us)
        .wrapping_add((*phases).base.sweep_duration_us)
}

pub unsafe fn GetCycleEventForMetricRecorder(
    type_: CollectionType,
    marking_type: Heap_MarkingType,
    sweeping_type: Heap_SweepingType,
    atomic_mark_us: isize,
    atomic_weak_us: isize,
    atomic_compact_us: isize,
    atomic_sweep_us: isize,
    incremental_mark_us: isize,
    incremental_sweep_us: isize,
    concurrent_mark_us: isize,
    concurrent_sweep_us: isize,
    objects_before_bytes: isize,
    objects_after_bytes: isize,
    objects_freed_bytes: isize,
    memory_before_bytes: isize,
    memory_after_bytes: isize,
    memory_freed_bytes: isize,
) -> MetricRecorder_GCCycle {
    rt::large!(event, MetricRecorder_GCCycle);
    MetricRecorder_GCCycle::ctor(event);
    (*event).type_ = if type_ == collection_type::kMajor {
        metric_recorder_gc_cycle_type::kMajor
    } else {
        metric_recorder_gc_cycle_type::kMinor
    };
    // MainThread.Incremental:
    (*event).main_thread_incremental.mark_duration_us =
        if marking_type != heap_marking_type::kAtomic { incremental_mark_us } else { -1 };
    (*event).main_thread_incremental.sweep_duration_us =
        if sweeping_type != heap_sweeping_type::kAtomic { incremental_sweep_us } else { -1 };
    // MainThread.Atomic:
    (*event).main_thread_atomic.base.mark_duration_us = atomic_mark_us;
    (*event).main_thread_atomic.weak_duration_us = atomic_weak_us;
    (*event).main_thread_atomic.compact_duration_us = atomic_compact_us;
    (*event).main_thread_atomic.base.sweep_duration_us = atomic_sweep_us;
    // MainThread:
    (*event).main_thread.base.mark_duration_us =
        (*event).main_thread_atomic.base.mark_duration_us.wrapping_add(incremental_mark_us);
    (*event).main_thread.weak_duration_us = (*event).main_thread_atomic.weak_duration_us;
    (*event).main_thread.compact_duration_us = (*event).main_thread_atomic.compact_duration_us;
    (*event).main_thread.base.sweep_duration_us =
        (*event).main_thread_atomic.base.sweep_duration_us.wrapping_add(incremental_sweep_us);
    // Total:
    (*event).total.base.mark_duration_us = (*event).main_thread.base.mark_duration_us.wrapping_add(concurrent_mark_us);
    (*event).total.weak_duration_us = (*event).main_thread.weak_duration_us;
    (*event).total.compact_duration_us = (*event).main_thread.compact_duration_us;
    (*event).total.base.sweep_duration_us =
        (*event).main_thread.base.sweep_duration_us.wrapping_add(concurrent_sweep_us);
    // Objects:
    (*event).objects.before_bytes = objects_before_bytes;
    (*event).objects.after_bytes = objects_after_bytes;
    (*event).objects.freed_bytes = objects_freed_bytes;
    // Memory:
    (*event).memory.before_bytes = memory_before_bytes;
    (*event).memory.after_bytes = memory_after_bytes;
    (*event).memory.freed_bytes = memory_freed_bytes;
    // Collection Rate:
    if (*event).objects.before_bytes == 0 {
        (*event).collection_rate_in_percent = 0.0;
    } else {
        (*event).collection_rate_in_percent =
            (*event).objects.freed_bytes as f64 / (*event).objects.before_bytes as f64;
    }
    // Efficiency:
    if (*event).objects.freed_bytes == 0 {
        (*event).efficiency_in_bytes_per_us = 0.0;
        (*event).main_thread_efficiency_in_bytes_per_us = 0.0;
    } else {
        // Here, SumPhases(event.main_thread) or even SumPhases(event.total) can be
        // zero if the clock resolution is not small enough and the entire GC was
        // very short, so the timed value was zero. This appears to happen on
        // Windows, see crbug.com/1338256 and crbug.com/1339180. In this case, we
        // are only here if the number of freed bytes is nonzero and the division
        // below produces an infinite value.
        (*event).efficiency_in_bytes_per_us =
            (*event).objects.freed_bytes as f64 / SumPhases(&raw const (*event).total) as f64;
        (*event).main_thread_efficiency_in_bytes_per_us =
            (*event).objects.freed_bytes as f64 / SumPhases(&raw const (*event).main_thread) as f64;
    }
    *event
}

impl StatsCollector {
    pub unsafe fn NotifySweepingCompleted(this: *mut Self, sweeping_type: Heap_SweepingType) {
        (*this).gc_state_ = stats_collector_garbage_collection_state::kNotRunning;
        (*this).current_.sweeping_type = sweeping_type;
        (*this).previous_ = (*this).current_;
        {
            rt::large!(t_1, StatsCollector_Event);
            StatsCollector_Event::ctor(t_1);
            (*this).current_ = *t_1;
        }
        if (*this).metric_recorder_.to_bool() {
            let event = GetCycleEventForMetricRecorder(
                (*this).previous_.collection_type,
                (*this).previous_.marking_type,
                (*this).previous_.sweeping_type,
                TimeDelta::InMicroseconds(&raw const (*this).previous_.scope_data[0]),
                TimeDelta::InMicroseconds(&raw const (*this).previous_.scope_data[1]),
                TimeDelta::InMicroseconds(&raw const (*this).previous_.scope_data[2]),
                TimeDelta::InMicroseconds(&raw const (*this).previous_.scope_data[3]),
                TimeDelta::InMicroseconds(&raw const (*this).previous_.scope_data[4]),
                TimeDelta::InMicroseconds(&raw const (*this).previous_.scope_data[5]),
                (*this).previous_.concurrent_scope_data[0],
                (*this).previous_.concurrent_scope_data[1],
                (*this).previous_.object_size_before_sweep_bytes as isize,
                (*this).marked_bytes_so_far_ as isize,
                (*this).previous_.object_size_before_sweep_bytes.wrapping_sub((*this).marked_bytes_so_far_) as isize,
                (*this).previous_.memory_size_before_sweep_bytes as isize,
                (*this)
                    .previous_
                    .memory_size_before_sweep_bytes
                    .wrapping_sub((*this).memory_freed_bytes_since_end_of_marking_ as usize) as isize,
                (*this).memory_freed_bytes_since_end_of_marking_,
            );
            let this_2 = (*this).metric_recorder_.op_arrow();
            ((**(this_2 as *const *const MetricRecorder_vtable)).AddMainThreadEvent)(this_2, &raw const event);
        }
    }

    pub unsafe fn allocated_memory_size(this: *const Self) -> usize {
        (*this).memory_allocated_bytes_.wrapping_sub((*this).memory_freed_bytes_since_end_of_marking_) as usize
    }

    pub unsafe fn allocated_object_size(this: *const Self) -> usize {
        (*this).marked_bytes_so_far_.wrapping_add((*this).allocated_bytes_since_end_of_marking_ as usize)
    }

    pub unsafe fn marked_bytes(this: *const Self) -> usize { (*this).marked_bytes_so_far_ }

    pub unsafe fn marked_bytes_on_current_cycle(this: *const Self) -> usize { (*this).current_.marked_bytes }

    pub unsafe fn marking_time(this: *const Self) -> TimeDelta {
        // During sweeping we refer to the current Event as that already holds the
        // correct marking information. In all other phases, the previous event holds
        // the most up-to-date marking information.
        let event: *const StatsCollector_Event =
            if (*this).gc_state_ == stats_collector_garbage_collection_state::kSweeping {
                &raw const (*this).current_
            } else {
                &raw const (*this).previous_
            };
        (*event).scope_data[0]
            .op_add((*event).scope_data[4])
            .op_add(TimeDelta::FromMicroseconds(Relaxed_Load_isize(&raw const (*event).concurrent_scope_data[0])))
    }

    pub unsafe fn NotifyAllocatedMemory(this: *mut Self, size: isize) {
        (*this).memory_allocated_bytes_ = (*this).memory_allocated_bytes_.wrapping_add(size);
        Self::internal_ForAllAllocationObservers_Lambda_Lambda_406_fd6af(
            this,
            StatsCollector_NotifyAllocatedMemory_Lambda { size },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_NotifyAllocatedMemory_Lambda {
    pub size: isize,
}

impl StatsCollector_NotifyAllocatedMemory_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollector_AllocationObserver) {
        ((**(observer as *const *const StatsCollector_AllocationObserver_vtable)).AllocatedSizeIncreased)(
            observer,
            (*this).size as usize,
        );
    }
}

impl StatsCollector {
    pub unsafe fn NotifyFreedMemory(this: *mut Self, size: isize) {
        (*this).memory_freed_bytes_since_end_of_marking_ =
            (*this).memory_freed_bytes_since_end_of_marking_.wrapping_add(size);
        Self::internal_ForAllAllocationObservers_Lambda_Lambda_406_efcf1(
            this,
            StatsCollector_NotifyFreedMemory_Lambda { size },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_NotifyFreedMemory_Lambda {
    pub size: isize,
}

impl StatsCollector_NotifyFreedMemory_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollector_AllocationObserver) {
        ((**(observer as *const *const StatsCollector_AllocationObserver_vtable)).AllocatedSizeDecreased)(
            observer,
            (*this).size as usize,
        );
    }
}

impl StatsCollector {
    pub unsafe fn IncrementDiscardedMemory(this: *mut Self, value: usize) {
        let old = __atomic_base_usize_1::fetch_add(&raw mut (*this).discarded_bytes_.base, value, memory_order_relaxed);
    }

    pub unsafe fn DecrementDiscardedMemory(this: *mut Self, value: usize) {
        let old = __atomic_base_usize_1::fetch_sub(&raw mut (*this).discarded_bytes_.base, value, memory_order_relaxed);
    }

    pub unsafe fn ResetDiscardedMemory(this: *mut Self) {
        __atomic_base_usize_0::store(&raw mut (*this).discarded_bytes_.base.base, 0, memory_order_relaxed);
    }

    pub unsafe fn discarded_memory_size(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).discarded_bytes_.base.base, memory_order_relaxed)
    }

    pub unsafe fn resident_memory_size(this: *const Self) -> usize {
        let allocated = Self::allocated_memory_size(this);
        let discarded = Self::discarded_memory_size(this);
        allocated.wrapping_sub(discarded)
    }

    pub unsafe fn RecordHistogramSample(this: *mut Self, scope_id_: StatsCollector_ScopeId, time: TimeDelta) {
        match scope_id_ {
            Self::kIncrementalMark => {
                let event = MetricRecorder_MainThreadIncrementalMark {
                    duration_us: TimeDelta::InMicroseconds(&raw const time),
                };
                let this_1 = (*this).metric_recorder_.op_arrow();
                ((**(this_1 as *const *const MetricRecorder_vtable)).AddMainThreadEvent_2)(this_1, &raw const event);
            }
            Self::kIncrementalSweep => {
                let event = MetricRecorder_MainThreadIncrementalSweep {
                    duration_us: TimeDelta::InMicroseconds(&raw const time),
                };
                let this_2 = (*this).metric_recorder_.op_arrow();
                ((**(this_2 as *const *const MetricRecorder_vtable)).AddMainThreadEvent_3)(this_2, &raw const event);
            }
            _ => {}
        }
    }
}

// Sink for various time and memory statistics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector {
    // Allocated bytes since the end of marking. These bytes are reset after
    // marking as they are accounted in marked_bytes then. May be negative in case
    // an object was explicitly freed that was marked as live in the previous
    // cycle.
    pub allocated_bytes_since_end_of_marking_: isize,
    pub time_of_last_end_of_marking_: TimeTicks,
    // Counters for allocation and free. The individual values are never negative
    // but their delta may be because of the same reason the overall
    // allocated_bytes_since_end_of_marking_ may be negative. Keep integer
    // arithmetic for simplicity.
    pub allocated_bytes_since_safepoint_: isize,
    pub explicitly_freed_bytes_since_safepoint_: isize,
    // The number of bytes marked so far. For young generation (with sticky bits)
    // keeps track of marked bytes across multiple GC cycles.
    pub marked_bytes_so_far_: usize,
    pub memory_allocated_bytes_: isize,
    pub memory_freed_bytes_since_end_of_marking_: isize,
    pub discarded_bytes_: atomic_usize,
    // vector to allow fast iteration of observers. Register/Unregisters only
    // happens on startup/teardown.
    pub allocation_observers_: vector_AllocationObserver_ptr,
    pub allocation_observer_deleted_: bool,
    pub gc_state_: StatsCollector_GarbageCollectionState,
    // The event being filled by the current GC cycle between NotifyMarkingStarted
    // and NotifySweepingFinished.
    pub current_: StatsCollector_Event,
    // The previous GC event which is populated at NotifySweepingFinished.
    pub previous_: StatsCollector_Event,
    pub metric_recorder_: unique_ptr_MetricRecorder,
    // |platform_| is used by the TRACE_EVENT_* macros.
    pub platform_: *mut Platform,
}

impl rt::Destroy for StatsCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollector) { StatsCollector::dtor(this) }
}

impl StatsCollector {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_MetricRecorder::dtor(&raw mut (*this).metric_recorder_);
        vector_AllocationObserver_ptr::dtor(&raw mut (*this).allocation_observers_);
    }
}

pub type StatsCollector_ScopeId = u32;
impl StatsCollector {
    pub const kAtomicMark: StatsCollector_ScopeId = 0;
    pub const kAtomicWeak: StatsCollector_ScopeId = 1;
    pub const kAtomicCompact: StatsCollector_ScopeId = 2;
    pub const kAtomicSweep: StatsCollector_ScopeId = 3;
    pub const kIncrementalMark: StatsCollector_ScopeId = 4;
    pub const kIncrementalSweep: StatsCollector_ScopeId = 5;
    pub const kNumHistogramScopeIds: StatsCollector_ScopeId = 6;
    pub const kUnmark: StatsCollector_ScopeId = 7;
    pub const kMarkIncrementalStart: StatsCollector_ScopeId = 8;
    pub const kMarkIncrementalFinalize: StatsCollector_ScopeId = 9;
    pub const kMarkAtomicPrologue: StatsCollector_ScopeId = 10;
    pub const kMarkAtomicEpilogue: StatsCollector_ScopeId = 11;
    pub const kMarkTransitiveClosure: StatsCollector_ScopeId = 12;
    pub const kMarkTransitiveClosureWithDeadline: StatsCollector_ScopeId = 13;
    pub const kMarkFlushEphemerons: StatsCollector_ScopeId = 14;
    pub const kMarkOnAllocation: StatsCollector_ScopeId = 15;
    pub const kMarkProcessBailOutObjects: StatsCollector_ScopeId = 16;
    pub const kMarkProcessMarkingWorklist: StatsCollector_ScopeId = 17;
    pub const kMarkProcessRetraceWorklist: StatsCollector_ScopeId = 18;
    pub const kMarkProcessWriteBarrierWorklist: StatsCollector_ScopeId = 19;
    pub const kMarkProcessNotFullyconstructedWorklist: StatsCollector_ScopeId = 20;
    pub const kMarkProcessEphemerons: StatsCollector_ScopeId = 21;
    pub const kMarkVisitRoots: StatsCollector_ScopeId = 22;
    pub const kMarkVisitNotFullyConstructedObjects: StatsCollector_ScopeId = 23;
    pub const kMarkVisitPersistents: StatsCollector_ScopeId = 24;
    pub const kMarkVisitCrossThreadPersistents: StatsCollector_ScopeId = 25;
    pub const kMarkVisitStack: StatsCollector_ScopeId = 26;
    pub const kMarkVisitRememberedSets: StatsCollector_ScopeId = 27;
    pub const kWeakContainerCallbacksProcessing: StatsCollector_ScopeId = 28;
    pub const kCustomCallbacksProcessing: StatsCollector_ScopeId = 29;
    pub const kSweepEmptyPages: StatsCollector_ScopeId = 30;
    pub const kSweepFinish: StatsCollector_ScopeId = 31;
    pub const kSweepFinalizeEmptyPages: StatsCollector_ScopeId = 32;
    pub const kSweepFinalizeSweptPages: StatsCollector_ScopeId = 33;
    pub const kSweepFinishIfOutOfWork: StatsCollector_ScopeId = 34;
    pub const kSweepInvokePreFinalizers: StatsCollector_ScopeId = 35;
    pub const kSweepInLowPriorityTask: StatsCollector_ScopeId = 36;
    pub const kSweepInTask: StatsCollector_ScopeId = 37;
    pub const kSweepInTaskForStatistics: StatsCollector_ScopeId = 38;
    pub const kSweepOnAllocation: StatsCollector_ScopeId = 39;
    pub const kSweepPages: StatsCollector_ScopeId = 40;
    pub const kNumScopeIds: StatsCollector_ScopeId = 41;
}

pub type StatsCollector_ConcurrentScopeId = u32;
impl StatsCollector {
    pub const kConcurrentMark: StatsCollector_ConcurrentScopeId = 0;
    pub const kConcurrentSweep: StatsCollector_ConcurrentScopeId = 1;
    pub const kConcurrentWeakCallback: StatsCollector_ConcurrentScopeId = 2;
    pub const kNumHistogramConcurrentScopeIds: StatsCollector_ConcurrentScopeId = 3;
    pub const kConcurrentMarkProcessEphemeronWorklist: StatsCollector_ConcurrentScopeId = 4;
    pub const kConcurrentMarkProcessMarkingWorklist: StatsCollector_ConcurrentScopeId = 5;
    pub const kConcurrentMarkProcessNotFullyconstructedWorklist: StatsCollector_ConcurrentScopeId = 6;
    pub const kConcurrentMarkProcessWriteBarrierWorklist: StatsCollector_ConcurrentScopeId = 7;
    pub const kNumConcurrentScopeIds: StatsCollector_ConcurrentScopeId = 8;
}

// POD to hold interesting data accumulated during a garbage collection cycle.
//
// The event is always fully populated when looking at previous events but
// may only be partially populated when looking at the current event.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_Event {
    pub scope_data: [TimeDelta; 6],
    pub concurrent_scope_data: [isize; 3],
    pub epoch: usize,
    pub collection_type: CollectionType,
    pub marking_type: Heap_MarkingType,
    pub sweeping_type: Heap_SweepingType,
    pub is_forced_gc: MarkingConfig_IsForcedGC,
    // Marked bytes collected during marking.
    pub marked_bytes: usize,
    pub object_size_before_sweep_bytes: usize,
    pub memory_size_before_sweep_bytes: usize,
}

pub type StatsCollector_ScopeContext = u32;
impl StatsCollector {
    pub const kMutatorThread: StatsCollector_ScopeContext = 0;
    pub const kConcurrentThread: StatsCollector_ScopeContext = 1;
}

// Trace a particular scope. Will emit a trace event and record the time in
// the corresponding StatsCollector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_InternalScope_1_1 {
    pub stats_collector_: *mut StatsCollector,
    pub start_time_: TimeTicks,
    pub scope_id_: StatsCollector_ConcurrentScopeId,
}

impl rt::Destroy for StatsCollector_InternalScope_1_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollector_InternalScope_1_1) { StatsCollector_InternalScope_1_1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_InternalScope_1_0 {
    pub stats_collector_: *mut StatsCollector,
    pub start_time_: TimeTicks,
    pub scope_id_: StatsCollector_ScopeId,
}

impl rt::Destroy for StatsCollector_InternalScope_1_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollector_InternalScope_1_0) { StatsCollector_InternalScope_1_0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_InternalScope_0_1 {
    pub stats_collector_: *mut StatsCollector,
    pub start_time_: TimeTicks,
    pub scope_id_: StatsCollector_ConcurrentScopeId,
}

impl rt::Destroy for StatsCollector_InternalScope_0_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollector_InternalScope_0_1) { StatsCollector_InternalScope_0_1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_InternalScope_0_0 {
    pub stats_collector_: *mut StatsCollector,
    pub start_time_: TimeTicks,
    pub scope_id_: StatsCollector_ScopeId,
}

impl rt::Destroy for StatsCollector_InternalScope_0_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollector_InternalScope_0_0) { StatsCollector_InternalScope_0_0::dtor(this) }
}

impl StatsCollector_InternalScope_1_1 {
    #[inline]
    pub unsafe fn new(stats_collector: *mut StatsCollector, scope_id: StatsCollector_ConcurrentScopeId) -> Self {
        let mut this = Self { stats_collector_: stats_collector, start_time_: TimeTicks::Now(), scope_id_: scope_id };
        Self::StartTrace(&raw mut this);
        this
    }
}

impl StatsCollector_InternalScope_1_0 {
    #[inline]
    pub unsafe fn new(stats_collector: *mut StatsCollector, scope_id: StatsCollector_ScopeId) -> Self {
        let mut this = Self { stats_collector_: stats_collector, start_time_: TimeTicks::Now(), scope_id_: scope_id };
        Self::StartTrace(&raw mut this);
        this
    }
}

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn new(stats_collector: *mut StatsCollector, scope_id: StatsCollector_ConcurrentScopeId) -> Self {
        let mut this = Self { stats_collector_: stats_collector, start_time_: TimeTicks::Now(), scope_id_: scope_id };
        Self::StartTrace(&raw mut this);
        this
    }
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn new(stats_collector: *mut StatsCollector, scope_id: StatsCollector_ScopeId) -> Self {
        let mut this = Self { stats_collector_: stats_collector, start_time_: TimeTicks::Now(), scope_id_: scope_id };
        Self::StartTrace(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_f64_9aa0(
        stats_collector: *mut StatsCollector,
        scope_id: StatsCollector_ScopeId,
        args: *const i8,
        args_4: f64,
        args_5: *const i8,
        args_6: *const i8,
    ) -> Self {
        let mut this = Self { stats_collector_: stats_collector, start_time_: TimeTicks::Now(), scope_id_: scope_id };
        Self::StartTrace_const_i8_ptr_f64_548d(&raw mut this, args, args_4, args_5, args_6);
        this
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_f64_679e(
        stats_collector: *mut StatsCollector,
        scope_id: StatsCollector_ScopeId,
        args: *const i8,
        args_4: f64,
        args_5: *const i8,
        args_6: usize,
    ) -> Self {
        let mut this = Self { stats_collector_: stats_collector, start_time_: TimeTicks::Now(), scope_id_: scope_id };
        Self::StartTrace_const_i8_ptr_f64_e44a(&raw mut this, args, args_4, args_5, args_6);
        this
    }
}

impl StatsCollector_InternalScope_1_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::StopTrace(this);
        Self::IncreaseScopeTime(this);
    }
}

impl StatsCollector_InternalScope_1_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::StopTrace(this);
        Self::IncreaseScopeTime(this);
    }
}

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::StopTrace(this);
        Self::IncreaseScopeTime(this);
    }
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::StopTrace(this);
        Self::IncreaseScopeTime(this);
    }
}

// Observer for allocated object size. May e.g. be used to implement heap
// growing heuristics. Observers may register/unregister observers at any
// time when being invoked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_AllocationObserver_vtable {
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut StatsCollector_AllocationObserver, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut StatsCollector_AllocationObserver, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut StatsCollector_AllocationObserver, usize),
    pub AllocatedSizeIncreased: unsafe fn(*mut StatsCollector_AllocationObserver, usize),
    pub AllocatedSizeDecreased: unsafe fn(*mut StatsCollector_AllocationObserver, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector_AllocationObserver {
    pub vptr: *const rt::Table,
}

pub static StatsCollector_AllocationObserver_VTABLE: rt::Const<
    (rt::VTable<StatsCollector_AllocationObserver_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollector_AllocationObserver_vtable {
        AllocatedObjectSizeIncreased: StatsCollector_AllocationObserver::AllocatedObjectSizeIncreased,
        AllocatedObjectSizeDecreased: StatsCollector_AllocationObserver::AllocatedObjectSizeDecreased,
        ResetAllocatedObjectSize: StatsCollector_AllocationObserver::ResetAllocatedObjectSize,
        AllocatedSizeIncreased: StatsCollector_AllocationObserver::AllocatedSizeIncreased,
        AllocatedSizeDecreased: StatsCollector_AllocationObserver::AllocatedSizeDecreased,
    },
},));

impl StatsCollector_AllocationObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const StatsCollector_AllocationObserver_VTABLE.0.0.slots as *const rt::Table }
    }

    // Called after observing at least
    // StatsCollector::kAllocationThresholdBytes changed bytes through
    // allocation or explicit free. Reports both, negative and positive
    // increments, to allow observer to decide whether absolute values or only
    // the deltas is interesting.
    //
    // May trigger GC.
    #[inline]
    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn AllocatedObjectSizeDecreased(this: *mut Self, p1: usize) {}

    // Called when the exact size of allocated object size is known. In
    // practice, this is after marking when marked bytes == allocated bytes.
    //
    // Must not trigger GC synchronously.
    #[inline]
    pub unsafe fn ResetAllocatedObjectSize(this: *mut Self, p1: usize) {}

    // Called upon allocating/releasing chunks of memory (e.g. pages) that can
    // contain objects.
    //
    // Must not trigger GC.
    #[inline]
    pub unsafe fn AllocatedSizeIncreased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn AllocatedSizeDecreased(this: *mut Self, p1: usize) {}
}

impl StatsCollector {
    // Observers are implemented using virtual calls. Avoid notifications below
    // reasonably interesting sizes.
    pub const kAllocationThresholdBytes: usize = 1024;
}

pub static StatsCollector_kAllocationThresholdBytes_: rt::Const<usize> =
    rt::Const::new(StatsCollector::kAllocationThresholdBytes);

impl StatsCollector {
    #[inline]
    pub unsafe fn GetPreviousEventForTesting(this: *const Self) -> *const StatsCollector_Event {
        &raw const (*this).previous_
    }

    #[inline]
    pub unsafe fn SetMetricRecorder(this: *mut Self, mut histogram_recorder: unique_ptr_MetricRecorder) {
        let _histogram_recorder = rt::guard(&raw mut histogram_recorder);
        unique_ptr_MetricRecorder::op_assign(&raw mut (*this).metric_recorder_, &raw mut histogram_recorder);
    }

    #[inline]
    pub unsafe fn GetMetricRecorder(this: *const Self) -> *mut MetricRecorder { (*this).metric_recorder_.get() }
}

pub type StatsCollector_GarbageCollectionState = u8;
pub mod stats_collector_garbage_collection_state {
    pub const kNotRunning: u8 = 0;
    pub const kUnmarking: u8 = 1;
    pub const kMarking: u8 = 2;
    pub const kSweeping: u8 = 3;
}

impl StatsCollector {
    pub unsafe fn internal_ForAllAllocationObservers_Lambda_Lambda_406_ec4df(
        this: *mut Self,
        callback: StatsCollector_NotifyMarkingCompleted_Lambda,
    ) {
        // Iterate using indices to allow push_back() of new observers.
        let mut i: usize = 0;
        while i < vector_AllocationObserver_ptr::size(&raw const (*this).allocation_observers_) {
            let observer = *vector_AllocationObserver_ptr::op_index(&raw mut (*this).allocation_observers_, i);
            if !observer.is_null() {
                StatsCollector_NotifyMarkingCompleted_Lambda::call(&raw const callback, observer);
            }
            i = i.wrapping_add(1);
        }
        if (*this).allocation_observer_deleted_ {
            vector_AllocationObserver_ptr::erase(
                &raw mut (*this).allocation_observers_,
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(remove_e598(
                    vector_AllocationObserver_ptr::begin(&raw mut (*this).allocation_observers_),
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                    &std::ptr::null_mut::<rt::c_void>(),
                )),
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                ),
            );
            (*this).allocation_observer_deleted_ = false;
        }
    }

    pub unsafe fn internal_ForAllAllocationObservers_Lambda_Lambda_406_fd6af(
        this: *mut Self,
        callback: StatsCollector_NotifyAllocatedMemory_Lambda,
    ) {
        // Iterate using indices to allow push_back() of new observers.
        let mut i: usize = 0;
        while i < vector_AllocationObserver_ptr::size(&raw const (*this).allocation_observers_) {
            let observer = *vector_AllocationObserver_ptr::op_index(&raw mut (*this).allocation_observers_, i);
            if !observer.is_null() {
                StatsCollector_NotifyAllocatedMemory_Lambda::call(&raw const callback, observer);
            }
            i = i.wrapping_add(1);
        }
        if (*this).allocation_observer_deleted_ {
            vector_AllocationObserver_ptr::erase(
                &raw mut (*this).allocation_observers_,
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(remove_e598(
                    vector_AllocationObserver_ptr::begin(&raw mut (*this).allocation_observers_),
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                    &std::ptr::null_mut::<rt::c_void>(),
                )),
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                ),
            );
            (*this).allocation_observer_deleted_ = false;
        }
    }

    pub unsafe fn internal_ForAllAllocationObservers_Lambda_Lambda_406_efcf1(
        this: *mut Self,
        callback: StatsCollector_NotifyFreedMemory_Lambda,
    ) {
        // Iterate using indices to allow push_back() of new observers.
        let mut i: usize = 0;
        while i < vector_AllocationObserver_ptr::size(&raw const (*this).allocation_observers_) {
            let observer = *vector_AllocationObserver_ptr::op_index(&raw mut (*this).allocation_observers_, i);
            if !observer.is_null() {
                StatsCollector_NotifyFreedMemory_Lambda::call(&raw const callback, observer);
            }
            i = i.wrapping_add(1);
        }
        if (*this).allocation_observer_deleted_ {
            vector_AllocationObserver_ptr::erase(
                &raw mut (*this).allocation_observers_,
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(remove_e598(
                    vector_AllocationObserver_ptr::begin(&raw mut (*this).allocation_observers_),
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                    &std::ptr::null_mut::<rt::c_void>(),
                )),
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                ),
            );
            (*this).allocation_observer_deleted_ = false;
        }
    }

    pub unsafe fn internal_ForAllAllocationObservers_Lambda_Lambda_406_2a83a(
        this: *mut Self,
        callback: StatsCollector_AllocatedObjectSizeSafepointImpl_Lambda,
    ) {
        // Iterate using indices to allow push_back() of new observers.
        let mut i: usize = 0;
        while i < vector_AllocationObserver_ptr::size(&raw const (*this).allocation_observers_) {
            let observer = *vector_AllocationObserver_ptr::op_index(&raw mut (*this).allocation_observers_, i);
            if !observer.is_null() {
                StatsCollector_AllocatedObjectSizeSafepointImpl_Lambda::call(&raw const callback, observer);
            }
            i = i.wrapping_add(1);
        }
        if (*this).allocation_observer_deleted_ {
            vector_AllocationObserver_ptr::erase(
                &raw mut (*this).allocation_observers_,
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(remove_e598(
                    vector_AllocationObserver_ptr::begin(&raw mut (*this).allocation_observers_),
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                    &std::ptr::null_mut::<rt::c_void>(),
                )),
                __wrap_iter_const_AllocationObserver_ptr_ptr::new_AllocationObserver_ptr_ptr_0(
                    vector_AllocationObserver_ptr::end(&raw mut (*this).allocation_observers_),
                ),
            );
            (*this).allocation_observer_deleted_ = false;
        }
    }
}

impl StatsCollector_InternalScope_1_1 {
    #[inline]
    pub unsafe fn StartTrace(this: *mut Self) { Self::StartTraceImpl(this); }
}

impl StatsCollector_InternalScope_1_0 {
    #[inline]
    pub unsafe fn StartTrace(this: *mut Self) { Self::StartTraceImpl(this); }
}

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn StartTrace(this: *mut Self) { Self::StartTraceImpl(this); }
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn StartTrace(this: *mut Self) { Self::StartTraceImpl(this); }

    #[inline]
    pub unsafe fn StartTrace_const_i8_ptr_f64_548d(
        this: *mut Self,
        args: *const i8,
        args_2: f64,
        args_3: *const i8,
        args_4: *const i8,
    ) {
        Self::StartTraceImpl_f64_const_i8_ptr(this, args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn StartTrace_const_i8_ptr_f64_e44a(
        this: *mut Self,
        args: *const i8,
        args_2: f64,
        args_3: *const i8,
        args_4: usize,
    ) {
        Self::StartTraceImpl_f64_usize(this, args, args_2, args_3, args_4);
    }
}

impl StatsCollector_InternalScope_1_1 {
    #[inline]
    pub unsafe fn StopTrace(this: *mut Self) { Self::StopTraceImpl(this); }
}

impl StatsCollector_InternalScope_1_0 {
    #[inline]
    pub unsafe fn StopTrace(this: *mut Self) { Self::StopTraceImpl(this); }
}

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn StopTrace(this: *mut Self) { Self::StopTraceImpl(this); }
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn StopTrace(this: *mut Self) { Self::StopTraceImpl(this); }
}

impl StatsCollector_InternalScope_1_1 {
    #[inline]
    pub unsafe fn StartTraceImpl(this: *mut Self) {}
}

impl StatsCollector_InternalScope_1_0 {
    #[inline]
    pub unsafe fn StartTraceImpl(this: *mut Self) {}
}

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn StartTraceImpl(this: *mut Self) {}
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn StartTraceImpl(this: *mut Self) {}

    #[inline]
    pub unsafe fn StartTraceImpl_f64_const_i8_ptr(
        this: *mut Self,
        k1: *const i8,
        v1: f64,
        k2: *const i8,
        v2: *const i8,
    ) {
    }

    #[inline]
    pub unsafe fn StartTraceImpl_f64_usize(this: *mut Self, k1: *const i8, v1: f64, k2: *const i8, v2: usize) {}
}

impl StatsCollector_InternalScope_1_1 {
    #[inline]
    pub unsafe fn StopTraceImpl(this: *mut Self) {}
}

impl StatsCollector_InternalScope_1_0 {
    #[inline]
    pub unsafe fn StopTraceImpl(this: *mut Self) {}
}

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn StopTraceImpl(this: *mut Self) {}
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn StopTraceImpl(this: *mut Self) {}
}

impl StatsCollector_InternalScope_1_1 {
    #[inline]
    pub unsafe fn IncreaseScopeTime(this: *mut Self) {
        // Only record top level scopes.
        if (*this).scope_id_ as i32
            >= if 1 == StatsCollector::kMutatorThread as i32 {
                StatsCollector::kNumHistogramScopeIds as i32
            } else {
                StatsCollector::kNumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time: TimeDelta = TimeTicks::Now().base.op_sub_TimeTicks((*this).start_time_);
        if 1 == StatsCollector::kMutatorThread as i32 {
            TimeDelta::op_add_assign(
                (&raw mut (*(*this).stats_collector_).current_.scope_data as *mut TimeDelta)
                    .offset((*this).scope_id_ as isize),
                time,
            );
            if (*(*this).stats_collector_).metric_recorder_.to_bool() {}
            return;
        }
        // scope_category == StatsCollector::ScopeContext::kConcurrentThread
        let us = TimeDelta::InMicroseconds(&raw const time);
        Relaxed_AtomicIncrement_isize(
            (&raw mut (*(*this).stats_collector_).current_.concurrent_scope_data as *mut isize)
                .offset((*this).scope_id_ as isize),
            us,
        );
    }
}

impl StatsCollector_InternalScope_1_0 {
    #[inline]
    pub unsafe fn IncreaseScopeTime(this: *mut Self) {
        // Only record top level scopes.
        if (*this).scope_id_ as i32
            >= if 0 == StatsCollector::kMutatorThread as i32 {
                StatsCollector::kNumHistogramScopeIds as i32
            } else {
                StatsCollector::kNumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time: TimeDelta = TimeTicks::Now().base.op_sub_TimeTicks((*this).start_time_);
        if 0 == StatsCollector::kMutatorThread as i32 {
            TimeDelta::op_add_assign(
                (&raw mut (*(*this).stats_collector_).current_.scope_data as *mut TimeDelta)
                    .offset((*this).scope_id_ as isize),
                time,
            );
            if (*(*this).stats_collector_).metric_recorder_.to_bool() {
                StatsCollector::RecordHistogramSample((*this).stats_collector_, (*this).scope_id_, time);
            }
            return;
        }
        // scope_category == StatsCollector::ScopeContext::kConcurrentThread
        let us = TimeDelta::InMicroseconds(&raw const time);
        Relaxed_AtomicIncrement_isize(
            (&raw mut (*(*this).stats_collector_).current_.concurrent_scope_data as *mut isize)
                .offset((*this).scope_id_ as isize),
            us,
        );
    }
}

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn IncreaseScopeTime(this: *mut Self) {
        // Only record top level scopes.
        if (*this).scope_id_ as i32
            >= if 1 == StatsCollector::kMutatorThread as i32 {
                StatsCollector::kNumHistogramScopeIds as i32
            } else {
                StatsCollector::kNumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time: TimeDelta = TimeTicks::Now().base.op_sub_TimeTicks((*this).start_time_);
        if 1 == StatsCollector::kMutatorThread as i32 {
            TimeDelta::op_add_assign(
                (&raw mut (*(*this).stats_collector_).current_.scope_data as *mut TimeDelta)
                    .offset((*this).scope_id_ as isize),
                time,
            );
            if (*(*this).stats_collector_).metric_recorder_.to_bool() {}
            return;
        }
        // scope_category == StatsCollector::ScopeContext::kConcurrentThread
        let us = TimeDelta::InMicroseconds(&raw const time);
        Relaxed_AtomicIncrement_isize(
            (&raw mut (*(*this).stats_collector_).current_.concurrent_scope_data as *mut isize)
                .offset((*this).scope_id_ as isize),
            us,
        );
    }
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn IncreaseScopeTime(this: *mut Self) {
        // Only record top level scopes.
        if (*this).scope_id_ as i32
            >= if 0 == StatsCollector::kMutatorThread as i32 {
                StatsCollector::kNumHistogramScopeIds as i32
            } else {
                StatsCollector::kNumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time: TimeDelta = TimeTicks::Now().base.op_sub_TimeTicks((*this).start_time_);
        if 0 == StatsCollector::kMutatorThread as i32 {
            TimeDelta::op_add_assign(
                (&raw mut (*(*this).stats_collector_).current_.scope_data as *mut TimeDelta)
                    .offset((*this).scope_id_ as isize),
                time,
            );
            if (*(*this).stats_collector_).metric_recorder_.to_bool() {
                StatsCollector::RecordHistogramSample((*this).stats_collector_, (*this).scope_id_, time);
            }
            return;
        }
        // scope_category == StatsCollector::ScopeContext::kConcurrentThread
        let us = TimeDelta::InMicroseconds(&raw const time);
        Relaxed_AtomicIncrement_isize(
            (&raw mut (*(*this).stats_collector_).current_.concurrent_scope_data as *mut isize)
                .offset((*this).scope_id_ as isize),
            us,
        );
    }
}
