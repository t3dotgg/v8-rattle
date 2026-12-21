// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/stats-collector.cc, src/heap/cppgc-internal/stats-collector.h

use std::ptr;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::platform::Platform;
use crate::lib::algorithm::find_wrap_iter;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::vector::vector;
use crate::src::base::atomicops::{relaxed_atomic_increment_isize, relaxed_load_isize};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::NewWithObject;
use crate::src::copies::lib::algorithm::remove_allocation_observer;
use crate::src::copies::lib::math::abs;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::metric_recorder::{
    GCCycle, GCCyclePhases, GCCycleType, MainThreadIncrementalMark, MainThreadIncrementalSweep, MetricRecorder,
};
use rt::{Place as _, Ptr, Text as _};

/// Sink for various time and memory statistics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollector {
    /// Allocated bytes since the end of marking. These bytes are reset after
    /// marking as they are accounted in marked_bytes then. May be negative in case
    /// an object was explicitly freed that was marked as live in the previous
    /// cycle.
    pub allocated_bytes_since_end_of_marking: isize,
    pub time_of_last_end_of_marking: TimeTicks,
    /// Counters for allocation and free. The individual values are never negative
    /// but their delta may be because of the same reason the overall
    /// allocated_bytes_since_end_of_marking may be negative. Keep integer
    /// arithmetic for simplicity.
    pub allocated_bytes_since_safepoint: isize,
    pub explicitly_freed_bytes_since_safepoint: isize,
    /// The number of bytes marked so far. For young generation (with sticky bits)
    /// keeps track of marked bytes across multiple GC cycles.
    pub marked_bytes_so_far: usize,
    pub memory_allocated_bytes: isize,
    pub memory_freed_bytes_since_end_of_marking: isize,
    pub discarded_bytes: atomic<usize, __atomic_base<usize>>,
    /// vector to allow fast iteration of observers. Register/Unregisters only
    /// happens on startup/teardown.
    pub allocation_observers:
        vector<Ptr<StatsCollectorAllocationObserver>, allocator<Ptr<StatsCollectorAllocationObserver>>>,
    pub allocation_observer_deleted: bool,
    pub gc_state: GarbageCollectionState,
    /// The event being filled by the current GC cycle between notify_marking_started
    /// and NotifySweepingFinished.
    pub current: StatsCollectorEvent,
    /// The previous GC event which is populated at NotifySweepingFinished.
    pub previous: StatsCollectorEvent,
    pub metric_recorder: unique_ptr<MetricRecorder, default_delete<MetricRecorder>>,
    /// |platform| is used by the TRACE_EVENT_* macros.
    pub platform: Ptr<Platform>,
}

impl StatsCollector {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.metric_recorder.destroy::<(), (), (), ()>();
        self.allocation_observers.destroy();
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatsCollectorScopeId {
    AtomicMark,
    AtomicWeak,
    AtomicCompact,
    AtomicSweep,
    IncrementalMark,
    IncrementalSweep,
    NumHistogramScopeIds,
    Unmark,
    MarkIncrementalStart,
    MarkIncrementalFinalize,
    MarkAtomicPrologue,
    MarkAtomicEpilogue,
    MarkTransitiveClosure,
    MarkTransitiveClosureWithDeadline,
    MarkFlushEphemerons,
    MarkOnAllocation,
    MarkProcessBailOutObjects,
    MarkProcessMarkingWorklist,
    MarkProcessRetraceWorklist,
    MarkProcessWriteBarrierWorklist,
    MarkProcessNotFullyconstructedWorklist,
    MarkProcessEphemerons,
    MarkVisitRoots,
    MarkVisitNotFullyConstructedObjects,
    MarkVisitPersistents,
    MarkVisitCrossThreadPersistents,
    MarkVisitStack,
    MarkVisitRememberedSets,
    WeakContainerCallbacksProcessing,
    CustomCallbacksProcessing,
    SweepEmptyPages,
    SweepFinish,
    SweepFinalizeEmptyPages,
    SweepFinalizeSweptPages,
    SweepFinishIfOutOfWork,
    SweepInvokePreFinalizers,
    SweepInLowPriorityTask,
    SweepInTask,
    SweepInTaskForStatistics,
    SweepOnAllocation,
    SweepPages,
    NumScopeIds,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConcurrentScopeId {
    ConcurrentMark,
    ConcurrentSweep,
    ConcurrentWeakCallback,
    NumHistogramConcurrentScopeIds,
    ConcurrentMarkProcessEphemeronWorklist,
    ConcurrentMarkProcessMarkingWorklist,
    ConcurrentMarkProcessNotFullyconstructedWorklist,
    ConcurrentMarkProcessWriteBarrierWorklist,
    NumConcurrentScopeIds,
}

/// POD to hold interesting data accumulated during a garbage collection cycle.
///
/// The event is always fully populated when looking at previous events but
/// may only be partially populated when looking at the current event.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorEvent {
    pub scope_data: [TimeDelta; StatsCollectorScopeId::NumHistogramScopeIds as usize],
    pub concurrent_scope_data: [isize; ConcurrentScopeId::NumHistogramConcurrentScopeIds as usize],
    pub epoch: usize,
    pub collection_type: CollectionType,
    pub marking_type: HeapMarkingType,
    pub sweeping_type: HeapSweepingType,
    pub is_forced_gc: IsForcedGC,
    /// Marked bytes collected during marking.
    pub marked_bytes: usize,
    pub object_size_before_sweep_bytes: usize,
    pub memory_size_before_sweep_bytes: usize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TraceCategory {
    Enabled,
    Disabled,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeContext {
    MutatorThread,
    ConcurrentThread,
}

/// Trace a particular scope. Will emit a trace event and record the time in
/// the corresponding StatsCollector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalScope<const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32, T = StatsCollectorScopeId> {
    pub stats_collector: Ptr<StatsCollector>,
    pub start_time: TimeTicks,
    pub scope_id: T,
}

impl<const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32, T: Copy> InternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T> {
    #[inline]
    pub unsafe fn new(stats_collector: Ptr<StatsCollector>, scope_id: T) -> Self {
        let this = Self { stats_collector, start_time: TimeTicks::now(), scope_id };
        // DCHECK_LE(0, scope_id);
        // DCHECK_LT(static_cast<int>(scope_id_), scope_category == kMutatorThread ? static_cast<int>(kNumScopeIds) :
        //     static_cast<int>(NumConcurrentScopeIds));
        // DCHECK_NE(static_cast<int>(scope_id), scope_category == MutatorThread ?
        //     static_cast<int>(NumHistogramScopeIds) : static_cast<int>(NumHistogramConcurrentScopeIds));
        this.start_trace();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: IncreaseScopeTime,
    {
        self.stop_trace();
        <Self as IncreaseScopeTime>::increase_scope_time(self);
    }

    #[inline]
    pub unsafe fn start_trace(&self) {
        // Top level scopes that contribute to histogram should always be enabled.
        // DCHECK_IMPLIES(static_cast<int>(scope_id) < (scope_category == MutatorThread ?
        //     static_cast<int>(NumHistogramScopeIds) : static_cast<int>(NumHistogramConcurrentScopeIds)),
        //     trace_category == StatsCollector::TraceCategory::Enabled);
        self.start_trace_impl();
    }

    #[inline]
    pub unsafe fn stop_trace(&self) { self.stop_trace_impl(); }

    #[inline]
    pub unsafe fn start_trace_impl(&self) {}

    #[inline]
    pub unsafe fn stop_trace_impl(&self) {}
}

impl InternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }> {
    #[inline]
    pub unsafe fn new_str<Args3: Copy>(
        stats_collector: Ptr<StatsCollector>,
        scope_id: StatsCollectorScopeId,
        args: Ptr<i8>,
        args_2: f64,
        args_3: Ptr<i8>,
        args_4: Args3,
    ) -> Self {
        let this = Self { stats_collector, start_time: TimeTicks::now(), scope_id };
        // DCHECK_LE(0, scope_id);
        // DCHECK_LT(static_cast<int>(scope_id_), scope_category == kMutatorThread ? static_cast<int>(kNumScopeIds) :
        //     static_cast<int>(NumConcurrentScopeIds));
        // DCHECK_NE(static_cast<int>(scope_id), scope_category == MutatorThread ?
        //     static_cast<int>(NumHistogramScopeIds) : static_cast<int>(NumHistogramConcurrentScopeIds));
        this.start_trace_str(args, args_2, args_3, args_4);
        this
    }

    #[inline]
    pub unsafe fn start_trace_str<Args3: Copy>(&self, args: Ptr<i8>, args_2: f64, args_3: Ptr<i8>, args_4: Args3) {
        // Top level scopes that contribute to histogram should always be enabled.
        // DCHECK_IMPLIES(static_cast<int>(scope_id) < (scope_category == MutatorThread ?
        //     static_cast<int>(NumHistogramScopeIds) : static_cast<int>(NumHistogramConcurrentScopeIds)),
        //     trace_category == StatsCollector::TraceCategory::Enabled);
        self.start_trace_impl_with_k1(args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn start_trace_impl_with_k1<Value2: Copy>(&self, _1: Ptr<i8>, v1: f64, _2: Ptr<i8>, v2: Value2) {}
}

#[cfg(not(feature = "libv8.so"))]
impl<const SCOPE_CATEGORY: u32, T: Copy> InternalScope<{ TraceCategory::Enabled as u32 }, SCOPE_CATEGORY, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn decrease_start_time_for_testing(&self, delta: TimeDelta) { self.start_time.sub_assign(delta); }
}

impl<const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32, T: Copy> rt::Destroy
    for InternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>
where
    InternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>: IncreaseScopeTime,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>) {
        InternalScope::<TRACE_CATEGORY, SCOPE_CATEGORY, T>::destroy(&*this)
    }
}

/// Observer for allocated object size. May e.g. be used to implement heap
/// growing heuristics. Observers may register/unregister observers at any
/// time when being invoked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorAllocationObserver {
    pub vptr: Ptr<rt::Table>,
}

impl StatsCollectorAllocationObserver {
    #[inline(always)]
    pub unsafe fn dyn_allocated_object_size_increased(&self, p1: usize) {
        ((*self.p().cast::<Ptr<StatsCollectorAllocationObserverVtable>>()).allocated_object_size_increased)(
            self.p().raw(),
            p1,
        )
    }

    /// Called after observing at least
    /// StatsCollector::ALLOCATION_THRESHOLD_BYTES changed bytes through
    /// allocation or explicit free. Reports both, negative and positive
    /// increments, to allow observer to decide whether absolute values or only
    /// the deltas is interesting.
    ///
    /// May trigger GC.
    #[inline]
    pub unsafe fn allocated_object_size_increased(&self, p1: usize) {}

    #[inline(always)]
    pub unsafe fn dyn_allocated_object_size_decreased(&self, p1: usize) {
        ((*self.p().cast::<Ptr<StatsCollectorAllocationObserverVtable>>()).allocated_object_size_decreased)(
            self.p().raw(),
            p1,
        )
    }

    #[inline]
    pub unsafe fn allocated_object_size_decreased(&self, p1: usize) {}

    #[inline(always)]
    pub unsafe fn dyn_reset_allocated_object_size(&self, p1: usize) {
        ((*self.p().cast::<Ptr<StatsCollectorAllocationObserverVtable>>()).reset_allocated_object_size)(
            self.p().raw(),
            p1,
        )
    }

    /// Called when the exact size of allocated object size is known. In
    /// practice, this is after marking when marked bytes == allocated bytes.
    ///
    /// Must not trigger GC synchronously.
    #[inline]
    pub unsafe fn reset_allocated_object_size(&self, p1: usize) {}

    #[inline(always)]
    pub unsafe fn dyn_allocated_size_increased(&self, p1: usize) {
        ((*self.p().cast::<Ptr<StatsCollectorAllocationObserverVtable>>()).allocated_size_increased)(self.p().raw(), p1)
    }

    /// Called upon allocating/releasing chunks of memory (e.g. pages) that can
    /// contain objects.
    ///
    /// Must not trigger GC.
    #[inline]
    pub unsafe fn allocated_size_increased(&self, p1: usize) {}

    #[inline(always)]
    pub unsafe fn dyn_allocated_size_decreased(&self, p1: usize) {
        ((*self.p().cast::<Ptr<StatsCollectorAllocationObserverVtable>>()).allocated_size_decreased)(self.p().raw(), p1)
    }

    #[inline]
    pub unsafe fn allocated_size_decreased(&self, p1: usize) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorAllocationObserverVtable {
    pub allocated_object_size_increased: unsafe fn(*mut StatsCollectorAllocationObserver, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut StatsCollectorAllocationObserver, usize),
    pub reset_allocated_object_size: unsafe fn(*mut StatsCollectorAllocationObserver, usize),
    pub allocated_size_increased: unsafe fn(*mut StatsCollectorAllocationObserver, usize),
    pub allocated_size_decreased: unsafe fn(*mut StatsCollectorAllocationObserver, usize),
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GarbageCollectionState {
    NotRunning,
    Unmarking,
    Marking,
    Sweeping,
}

impl StatsCollectorScopeId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NumScopeIds as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ConcurrentScopeId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NumConcurrentScopeIds as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl StatsCollectorAllocationObserver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(STATS_COLLECTOR_ALLOCATION_OBSERVER_VTABLE)) } }
}

pub static STATS_COLLECTOR_ALLOCATION_OBSERVER_VTABLE: rt::Const<
    (rt::VTable<StatsCollectorAllocationObserverVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StatsCollectorAllocationObserverVtable {
        allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
        allocated_object_size_decreased: |p0, p1| unsafe { (*p0).allocated_object_size_decreased(p1) },
        reset_allocated_object_size: |p0, p1| unsafe { (*p0).reset_allocated_object_size(p1) },
        allocated_size_increased: |p0, p1| unsafe { (*p0).allocated_size_increased(p1) },
        allocated_size_decreased: |p0, p1| unsafe { (*p0).allocated_size_decreased(p1) },
    },
},));

impl StatsCollector {
    /// Observers are implemented using virtual calls. Avoid notifications below
    /// reasonably interesting sizes.
    pub const ALLOCATION_THRESHOLD_BYTES: usize = 1024;
}

pub static ALLOCATION_THRESHOLD_BYTES_STATIC: rt::Const<usize> =
    rt::Const::new(StatsCollector::ALLOCATION_THRESHOLD_BYTES);

impl StatsCollector {
    #[inline]
    pub unsafe fn get_previous_event_for_testing(&self) -> Ptr<StatsCollectorEvent> { self.previous.p() }

    #[inline]
    pub unsafe fn set_metric_recorder(
        &self,
        mut histogram_recorder: unique_ptr<MetricRecorder, default_delete<MetricRecorder>>,
    ) {
        let _histogram_recorder = rt::guard(histogram_recorder.p());
        self.metric_recorder.assign_move::<(), (), ()>(histogram_recorder.p());
    }

    #[inline]
    pub unsafe fn get_metric_recorder(&self) -> Ptr<MetricRecorder> { self.metric_recorder.get() }
}

impl rt::Destroy for StatsCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollector) { StatsCollector::destroy(&*this) }
}

impl<T: Copy, const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32> NewWithObject<Ptr<StatsCollector>, T>
    for InternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>
{
    #[inline(always)]
    unsafe fn new(stats_collector: Ptr<StatsCollector>, scope_id: T) -> Self {
        InternalScope::<TRACE_CATEGORY, SCOPE_CATEGORY, T>::new(stats_collector, scope_id)
    }
}

pub trait IncreaseScopeTime: Sized {
    unsafe fn increase_scope_time(&self);
}

impl StatsCollector {
    /// Invokes |callback| for all registered observers.
    pub unsafe fn for_all_allocation_observers(&self, callback: impl Fn(Ptr<StatsCollectorAllocationObserver>) + Copy) {
        // Iterate using indices to allow push_back() of new observers.
        let mut i: usize = 0;
        while i < self.allocation_observers.size() {
            let observer = *self.allocation_observers.index_mut(i);
            if !observer.is_null() {
                callback(observer);
            }
            i += 1;
        }
        if self.allocation_observer_deleted {
            self.allocation_observers.erase_wrap_iter(
                __wrap_iter::from_ptr(remove_allocation_observer(
                    self.allocation_observers.begin_mut(),
                    self.allocation_observers.end_mut(),
                    Ptr::to(&mut Ptr::null()),
                )),
                __wrap_iter::from_ptr(self.allocation_observers.end_mut()),
            );
            self.m().allocation_observer_deleted = false;
        }
    }
}

impl<const TRACE_CATEGORY: u32>
    InternalScope<TRACE_CATEGORY, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>
{
    #[inline]
    pub unsafe fn increase_scope_time(&self) {
        // DCHECK_NE(GarbageCollectionState::NotRunning, stats_collector->gc_state);
        // Only record top level scopes.
        if self.scope_id as i32
            >= if ScopeContext::ConcurrentThread == ScopeContext::MutatorThread {
                StatsCollectorScopeId::NumHistogramScopeIds as i32
            } else {
                ConcurrentScopeId::NumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time = TimeTicks::now().sub(self.start_time);
        if ScopeContext::ConcurrentThread == ScopeContext::MutatorThread {
            self.stats_collector
                .current
                .scope_data
                .p()
                .cast::<TimeDelta>()
                .offset(self.scope_id as isize)
                .add_assign(time);
            self.stats_collector.metric_recorder.to_bool();
            return;
        }
        // scope_category == StatsCollector::ScopeContext::ConcurrentThread
        let us = time.in_microseconds();
        relaxed_atomic_increment_isize(
            self.stats_collector.current.concurrent_scope_data.p().cast::<isize>().offset(self.scope_id as isize),
            us,
        );
    }
}

impl<const TRACE_CATEGORY: u32> InternalScope<TRACE_CATEGORY, { ScopeContext::MutatorThread as u32 }> {
    #[inline]
    pub unsafe fn increase_scope_time(&self) {
        // DCHECK_NE(GarbageCollectionState::NotRunning, stats_collector->gc_state);
        // Only record top level scopes.
        if self.scope_id as i32
            >= if ScopeContext::MutatorThread == ScopeContext::MutatorThread {
                StatsCollectorScopeId::NumHistogramScopeIds as i32
            } else {
                ConcurrentScopeId::NumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time = TimeTicks::now().sub(self.start_time);
        if ScopeContext::MutatorThread == ScopeContext::MutatorThread {
            self.stats_collector
                .current
                .scope_data
                .p()
                .cast::<TimeDelta>()
                .offset(self.scope_id as isize)
                .add_assign(time);
            if self.stats_collector.metric_recorder.to_bool() {
                self.stats_collector.record_histogram_sample(self.scope_id, time);
            }
            return;
        }
        // scope_category == StatsCollector::ScopeContext::ConcurrentThread
        let us = time.in_microseconds();
        relaxed_atomic_increment_isize(
            self.stats_collector.current.concurrent_scope_data.p().cast::<isize>().offset(self.scope_id as isize),
            us,
        );
    }
}

impl<const TRACE_CATEGORY: u32> IncreaseScopeTime
    for InternalScope<TRACE_CATEGORY, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>
{
    #[inline(always)]
    unsafe fn increase_scope_time(&self) {
        InternalScope::<TRACE_CATEGORY, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>::increase_scope_time(self)
    }
}

impl<const TRACE_CATEGORY: u32> IncreaseScopeTime
    for InternalScope<TRACE_CATEGORY, { ScopeContext::MutatorThread as u32 }>
{
    #[inline(always)]
    unsafe fn increase_scope_time(&self) {
        <InternalScope<TRACE_CATEGORY, { ScopeContext::MutatorThread as u32 }>>::increase_scope_time(self)
    }
}

impl StatsCollector {
    pub unsafe fn construct(&self, platform: Ptr<Platform>) {
        self.m().allocated_bytes_since_end_of_marking = 0;
        self.m().time_of_last_end_of_marking = TimeTicks::now();
        self.m().allocated_bytes_since_safepoint = 0;
        self.m().explicitly_freed_bytes_since_safepoint = 0;
        self.m().marked_bytes_so_far = 0;
        self.m().memory_allocated_bytes = 0;
        self.m().memory_freed_bytes_since_end_of_marking = 0;
        self.m().discarded_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().allocation_observers =
            vector::<Ptr<StatsCollectorAllocationObserver>, allocator<Ptr<StatsCollectorAllocationObserver>>>::new();
        self.m().allocation_observer_deleted = false;
        self.m().gc_state = GarbageCollectionState::NotRunning;
        self.current.construct();
        self.previous.construct();
        self.m().metric_recorder = unique_ptr::<MetricRecorder, default_delete<MetricRecorder>>::new();
        self.m().platform = platform;
    }

    pub unsafe fn register_observer(&self, observer: Ptr<StatsCollectorAllocationObserver>) {
        // DCHECK_EQ(allocation_observers.end(), std::find(allocation_observers.begin(), allocation_observers.end(),
        //     observer));
        self.allocation_observers.push_back_copy(observer);
    }

    pub unsafe fn unregister_observer(&self, observer: Ptr<StatsCollectorAllocationObserver>) {
        let it = find_wrap_iter::<_, _, *mut StatsCollectorAllocationObserver>(
            self.allocation_observers.begin_mut(),
            self.allocation_observers.end_mut(),
            observer.p(),
        );
        // DCHECK_NE(allocation_observers.end(), it);
        *it.deref().m() = Ptr::null();
        self.m().allocation_observer_deleted = true;
    }

    pub unsafe fn notify_allocation(&self, bytes: usize) {
        // The current GC may not have been started. This is ok as recording considers
        // the whole time range between garbage collections.
        self.m().allocated_bytes_since_safepoint = self.allocated_bytes_since_safepoint.wrapping_add(bytes as isize);
    }

    pub unsafe fn notify_explicit_free(&self, bytes: usize) {
        // See IncreaseAllocatedObjectSize for lifetime of the counter.
        self.m().explicitly_freed_bytes_since_safepoint =
            self.explicitly_freed_bytes_since_safepoint.wrapping_add(bytes as isize);
    }

    /// Safepoints should only be invoked when garbage collections are possible.
    /// This is necessary as increments and decrements are reported as close to
    /// their actual allocation/reclamation as possible.
    pub unsafe fn notify_safe_point_for_conservative_collection(&self) {
        if abs(self.allocated_bytes_since_safepoint.wrapping_sub(self.explicitly_freed_bytes_since_safepoint))
            >= Self::ALLOCATION_THRESHOLD_BYTES as isize
        {
            self.allocated_object_size_safepoint_impl();
        }
    }

    pub unsafe fn notify_safe_point_for_testing(&self) { self.allocated_object_size_safepoint_impl(); }

    pub unsafe fn allocated_object_size_safepoint_impl(&self) {
        self.m().allocated_bytes_since_end_of_marking = self.allocated_bytes_since_end_of_marking.wrapping_add(
            self.allocated_bytes_since_safepoint.wrapping_sub(self.explicitly_freed_bytes_since_safepoint),
        );
        // Save the epoch to avoid clearing counters when a GC happened, see below.
        let saved_epoch = self.current.epoch;
        // These observer methods may start or finalize GC. In case they trigger a
        // final GC pause, the delta counters are reset there and the following
        // observer calls are called with '0' updates.
        self.for_all_allocation_observers(move |observer: Ptr<StatsCollectorAllocationObserver>| {
            // Recompute delta here so that a GC finalization is able to clear the
            // delta for other observer calls.
            let delta = self.allocated_bytes_since_safepoint.wrapping_sub(self.explicitly_freed_bytes_since_safepoint);
            if delta < 0 {
                observer.dyn_allocated_object_size_decreased(delta.wrapping_neg() as usize);
            } else {
                observer.dyn_allocated_object_size_increased(delta as usize);
            }
        });
        // Only clear the counters when no garbage collection happened. In case of a
        // garbage collection in the callbacks, the counters have been cleared by
        // `NotifyMarkingFinished()`. In addition, atomic sweeping may have already
        // allocated new memory which would be dropped from accounting in case
        // of clearing here.
        if saved_epoch == self.current.epoch {
            self.m().allocated_bytes_since_safepoint = 0;
            self.m().explicitly_freed_bytes_since_safepoint = 0;
        }
    }
}

impl StatsCollectorEvent {
    pub unsafe fn construct(&self) {
        rt::construct_array(self.scope_data.p().cast::<TimeDelta>(), rt::len(self.scope_data.p()), |e_1| {
            *e_1.m() = TimeDelta::new()
        });
        self.m().concurrent_scope_data = [0; ConcurrentScopeId::NumHistogramConcurrentScopeIds as usize];
        self.m().epoch = usize::MAX;
        self.m().collection_type = CollectionType::Major;
        self.m().marking_type = HeapMarkingType::Atomic;
        self.m().sweeping_type = HeapSweepingType::Atomic;
        self.m().is_forced_gc = IsForcedGC::NotForced;
        self.m().marked_bytes = 0;
        self.m().object_size_before_sweep_bytes = usize::MAX;
        self.m().memory_size_before_sweep_bytes = usize::MAX;
        self.m().epoch = EPOCH_COUNTER.p().fetch_add(1, MEMORY_ORDER_SEQ_CST);
    }
}

pub static EPOCH_COUNTER: rt::Global<atomic<usize, __atomic_base<usize>>> = rt::Global::zeroed();

impl StatsCollector {
    /// Indicates a new garbage collection cycle. The phase is optional and is only
    /// used for major GC when generational GC is enabled.
    pub unsafe fn notify_unmarking_started(&self, collection_type: CollectionType) {
        rt::dcheck!(matches!(self.gc_state, GarbageCollectionState::NotRunning));
        rt::dcheck!(matches!(collection_type, CollectionType::Major));
        self.m().gc_state = GarbageCollectionState::Unmarking;
    }

    /// Indicates a new minor garbage collection cycle or a major, if generational
    /// GC is not enabled.
    pub unsafe fn notify_marking_started(
        &self,
        collection_type: CollectionType,
        marking_type: HeapMarkingType,
        is_forced_gc: IsForcedGC,
    ) {
        rt::dcheck!(
            !!matches!(self.gc_state, GarbageCollectionState::NotRunning)
                || (matches!(self.gc_state, GarbageCollectionState::Unmarking)
                    && matches!(collection_type, CollectionType::Major))
        );
        self.m().current.collection_type = collection_type;
        self.m().current.is_forced_gc = is_forced_gc;
        self.m().current.marking_type = marking_type;
        self.m().gc_state = GarbageCollectionState::Marking;
    }

    /// Indicates that marking of the current garbage collection cycle is
    /// completed.
    pub unsafe fn notify_marking_completed(&self, marked_bytes: usize) {
        rt::dcheck!(matches!(self.gc_state, GarbageCollectionState::Marking));
        self.m().gc_state = GarbageCollectionState::Sweeping;
        self.m().current.marked_bytes = marked_bytes;
        self.m().current.object_size_before_sweep_bytes = self
            .marked_bytes_so_far
            .wrapping_add(self.allocated_bytes_since_end_of_marking as usize)
            .wrapping_add(self.allocated_bytes_since_safepoint as usize)
            .wrapping_sub(self.explicitly_freed_bytes_since_safepoint as usize);
        self.m().allocated_bytes_since_safepoint = 0;
        self.m().explicitly_freed_bytes_since_safepoint = 0;
        if matches!(self.current.collection_type, CollectionType::Major) {
            self.m().marked_bytes_so_far = 0;
        }
        self.m().marked_bytes_so_far = self.marked_bytes_so_far.wrapping_add(marked_bytes);
        rt::dcheck!(self.memory_freed_bytes_since_end_of_marking <= self.memory_allocated_bytes);
        self.m().memory_allocated_bytes =
            self.memory_allocated_bytes.wrapping_sub(self.memory_freed_bytes_since_end_of_marking);
        self.m().current.memory_size_before_sweep_bytes = self.memory_allocated_bytes as usize;
        self.m().memory_freed_bytes_since_end_of_marking = 0;
        self.for_all_allocation_observers(move |observer: Ptr<StatsCollectorAllocationObserver>| {
            observer.dyn_reset_allocated_object_size(self.marked_bytes_so_far);
        });
        // HeapGrowing would use the below fields to estimate allocation rate during
        // execution of reset_allocated_object_size.
        self.m().allocated_bytes_since_end_of_marking = 0;
        self.m().time_of_last_end_of_marking = TimeTicks::now();
    }

    pub unsafe fn get_recent_allocation_speed_in_bytes_per_ms(&self) -> f64 {
        let current_time = TimeTicks::now();
        // DCHECK_LE(time_of_last_end_of_marking, current_time);
        if self.time_of_last_end_of_marking.eq(current_time.base) {
            return 0.0;
        }
        self.allocated_bytes_since_end_of_marking as f64
            / current_time.sub(self.time_of_last_end_of_marking).in_milliseconds_f()
    }
}

// DCHECK_LE(0, phases.mark_duration_us);
// DCHECK_LE(0, phases.weak_duration_us);
// DCHECK_LE(0, phases.compact_duration_us);
// DCHECK_LE(0, phases.sweep_duration_us);
pub unsafe fn sum_phases(phases: Ptr<GCCyclePhases>) -> isize {
    phases
        .mark_duration_us
        .wrapping_add(phases.weak_duration_us)
        .wrapping_add(phases.compact_duration_us)
        .wrapping_add(phases.sweep_duration_us)
}

pub unsafe fn get_cycle_event_for_metric_recorder(
    type_: CollectionType,
    marking_type: HeapMarkingType,
    sweeping_type: HeapSweepingType,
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
) -> GCCycle {
    rt::local!(event = GCCycle::construct());
    event.m().type_ = if matches!(type_, CollectionType::Major) { GCCycleType::Major } else { GCCycleType::Minor };
    // MainThread.Incremental:
    event.m().main_thread_incremental.mark_duration_us =
        if !matches!(marking_type, HeapMarkingType::Atomic) { incremental_mark_us } else { -1 };
    event.m().main_thread_incremental.sweep_duration_us =
        if !matches!(sweeping_type, HeapSweepingType::Atomic) { incremental_sweep_us } else { -1 };
    // MainThread.atomic:
    event.m().main_thread_atomic.mark_duration_us = atomic_mark_us;
    event.m().main_thread_atomic.weak_duration_us = atomic_weak_us;
    event.m().main_thread_atomic.compact_duration_us = atomic_compact_us;
    event.m().main_thread_atomic.sweep_duration_us = atomic_sweep_us;
    // MainThread:
    event.m().main_thread.mark_duration_us =
        event.main_thread_atomic.mark_duration_us.wrapping_add(incremental_mark_us);
    event.m().main_thread.weak_duration_us = event.main_thread_atomic.weak_duration_us;
    event.m().main_thread.compact_duration_us = event.main_thread_atomic.compact_duration_us;
    event.m().main_thread.sweep_duration_us =
        event.main_thread_atomic.sweep_duration_us.wrapping_add(incremental_sweep_us);
    // Total:
    event.m().total.mark_duration_us = event.main_thread.mark_duration_us.wrapping_add(concurrent_mark_us);
    event.m().total.weak_duration_us = event.main_thread.weak_duration_us;
    event.m().total.compact_duration_us = event.main_thread.compact_duration_us;
    event.m().total.sweep_duration_us = event.main_thread.sweep_duration_us.wrapping_add(concurrent_sweep_us);
    // Objects:
    event.m().objects.before_bytes = objects_before_bytes;
    event.m().objects.after_bytes = objects_after_bytes;
    event.m().objects.freed_bytes = objects_freed_bytes;
    // Memory:
    event.m().memory.before_bytes = memory_before_bytes;
    event.m().memory.after_bytes = memory_after_bytes;
    event.m().memory.freed_bytes = memory_freed_bytes;
    // Collection Rate:
    if event.objects.before_bytes == 0 {
        event.m().collection_rate_in_percent = 0.0;
    } else {
        event.m().collection_rate_in_percent = event.objects.freed_bytes as f64 / event.objects.before_bytes as f64;
    }
    // Efficiency:
    if event.objects.freed_bytes == 0 {
        event.m().efficiency_in_bytes_per_us = 0.0;
        event.m().main_thread_efficiency_in_bytes_per_us = 0.0;
    } else {
        // Here, sum_phases(event.main_thread) or even sum_phases(event.total) can be
        // zero if the clock resolution is not small enough and the entire GC was
        // very short, so the timed value was zero. This appears to happen on
        // Windows, see crbug.com/1338256 and crbug.com/1339180. In this case, we
        // are only here if the number of freed bytes is nonzero and the division
        // below produces an infinite value.
        event.m().efficiency_in_bytes_per_us = event.objects.freed_bytes as f64 / sum_phases(event.total.p()) as f64;
        event.m().main_thread_efficiency_in_bytes_per_us =
            event.objects.freed_bytes as f64 / sum_phases(event.main_thread.p()) as f64;
    }
    *event
}

impl StatsCollector {
    /// Indicates the end of a garbage collection cycle. This means that sweeping
    /// is finished at this point.
    pub unsafe fn notify_sweeping_completed(&self, sweeping_type: HeapSweepingType) {
        rt::dcheck!(matches!(self.gc_state, GarbageCollectionState::Sweeping));
        self.m().gc_state = GarbageCollectionState::NotRunning;
        self.m().current.sweeping_type = sweeping_type;
        self.m().previous = self.current;
        {
            rt::local!(t = StatsCollectorEvent::construct());
            self.m().current = *t;
        }
        rt::dcheck!(
            !matches!(self.previous.marking_type, HeapMarkingType::Atomic)
                || self.previous.scope_data[StatsCollectorScopeId::IncrementalMark as usize].is_zero()
        );
        rt::dcheck!(
            !matches!(self.previous.sweeping_type, HeapSweepingType::Atomic)
                || self.previous.scope_data[StatsCollectorScopeId::IncrementalSweep as usize].is_zero()
        );
        if self.metric_recorder.to_bool() {
            // objects_before
            // objects_after
            // objects_freed
            // memory_before
            // memory_after
            // memory_freed
            let event = get_cycle_event_for_metric_recorder(
                self.previous.collection_type,
                self.previous.marking_type,
                self.previous.sweeping_type,
                self.previous.scope_data[StatsCollectorScopeId::AtomicMark as usize].in_microseconds(),
                self.previous.scope_data[StatsCollectorScopeId::AtomicWeak as usize].in_microseconds(),
                self.previous.scope_data[StatsCollectorScopeId::AtomicCompact as usize].in_microseconds(),
                self.previous.scope_data[StatsCollectorScopeId::AtomicSweep as usize].in_microseconds(),
                self.previous.scope_data[StatsCollectorScopeId::IncrementalMark as usize].in_microseconds(),
                self.previous.scope_data[StatsCollectorScopeId::IncrementalSweep as usize].in_microseconds(),
                self.previous.concurrent_scope_data[ConcurrentScopeId::ConcurrentMark as usize],
                self.previous.concurrent_scope_data[ConcurrentScopeId::ConcurrentSweep as usize],
                self.previous.object_size_before_sweep_bytes as isize,
                self.marked_bytes_so_far as isize,
                self.previous.object_size_before_sweep_bytes.wrapping_sub(self.marked_bytes_so_far) as isize,
                self.previous.memory_size_before_sweep_bytes as isize,
                (self.previous.memory_size_before_sweep_bytes as isize)
                    .wrapping_sub(self.memory_freed_bytes_since_end_of_marking),
                self.memory_freed_bytes_since_end_of_marking,
            );
            self.metric_recorder.dyn_add_main_thread_event(event.p());
        }
    }

    pub unsafe fn allocated_memory_size(&self) -> usize {
        self.memory_allocated_bytes.wrapping_sub(self.memory_freed_bytes_since_end_of_marking) as usize
    }

    /// Size of live objects in bytes  on the heap. Based on the most recent marked
    /// bytes and the bytes allocated since last marking.
    pub unsafe fn allocated_object_size(&self) -> usize {
        self.marked_bytes_so_far.wrapping_add(self.allocated_bytes_since_end_of_marking as usize)
    }

    /// Returns the overall marked bytes count, i.e. if young generation is
    /// enabled, it returns the accumulated number. Should not be called during
    /// marking.
    // DCHECK_NE(GarbageCollectionState::Marking, gc_state);
    pub unsafe fn marked_bytes(&self) -> usize { self.marked_bytes_so_far }

    /// Returns the marked bytes for the current cycle. Should only be called
    /// within GC cycle.
    // DCHECK_NE(GarbageCollectionState::NotRunning, gc_state);
    pub unsafe fn marked_bytes_on_current_cycle(&self) -> usize { self.current.marked_bytes }

    /// Returns the overall duration of the most recent marking phase. Should not
    /// be called during marking.
    pub unsafe fn marking_time(&self) -> TimeDelta {
        rt::dcheck!(!matches!(self.gc_state, GarbageCollectionState::Marking));
        // During sweeping we refer to the current Event as that already holds the
        // correct marking information. In all other phases, the previous event holds
        // the most up-to-date marking information.
        let event: Ptr<StatsCollectorEvent> = if matches!(self.gc_state, GarbageCollectionState::Sweeping) {
            self.current.p()
        } else {
            self.previous.p()
        };
        event.scope_data[StatsCollectorScopeId::AtomicMark as usize]
            .add(event.scope_data[StatsCollectorScopeId::IncrementalMark as usize])
            .add(TimeDelta::from_microseconds(relaxed_load_isize(
                event.concurrent_scope_data[ConcurrentScopeId::ConcurrentMark as usize].p().raw(),
            )))
    }

    pub unsafe fn notify_allocated_memory(&self, size: isize) {
        self.m().memory_allocated_bytes = self.memory_allocated_bytes.wrapping_add(size);
        self.for_all_allocation_observers(move |observer: Ptr<StatsCollectorAllocationObserver>| {
            observer.dyn_allocated_size_increased(size as usize);
        });
    }

    pub unsafe fn notify_freed_memory(&self, size: isize) {
        self.m().memory_freed_bytes_since_end_of_marking =
            self.memory_freed_bytes_since_end_of_marking.wrapping_add(size);
        self.for_all_allocation_observers(move |observer: Ptr<StatsCollectorAllocationObserver>| {
            observer.dyn_allocated_size_decreased(size as usize);
        });
    }

    pub unsafe fn increment_discarded_memory(&self, value: usize) {
        self.discarded_bytes.fetch_add(value, MEMORY_ORDER_RELAXED);
        // DCHECK_GE(old + value, old);
    }

    pub unsafe fn decrement_discarded_memory(&self, value: usize) {
        self.discarded_bytes.fetch_sub(value, MEMORY_ORDER_RELAXED);
        // DCHECK_GE(old, old - value);
    }

    pub unsafe fn reset_discarded_memory(&self) { self.discarded_bytes.store(0, MEMORY_ORDER_RELAXED); }

    pub unsafe fn discarded_memory_size(&self) -> usize { self.discarded_bytes.load(MEMORY_ORDER_RELAXED) }

    pub unsafe fn resident_memory_size(&self) -> usize {
        let allocated = self.allocated_memory_size();
        let discarded = self.discarded_memory_size();
        rt::dcheck!(!(allocated == 0) || discarded == 0);
        rt::dcheck!(!(allocated > 0) || allocated > discarded);
        allocated.wrapping_sub(discarded)
    }

    pub unsafe fn record_histogram_sample(&self, scope_id_: StatsCollectorScopeId, time: TimeDelta) {
        match scope_id_ {
            StatsCollectorScopeId::IncrementalMark => {
                let event = MainThreadIncrementalMark { duration_us: time.in_microseconds() };
                self.metric_recorder.dyn_add_main_thread_event_main_thread_incremental_mark(event.p());
            }
            StatsCollectorScopeId::IncrementalSweep => {
                let event = MainThreadIncrementalSweep { duration_us: time.in_microseconds() };
                self.metric_recorder.dyn_add_main_thread_event_main_thread_incremental_sweep(event.p());
            }
            _ => {}
        }
    }
}
