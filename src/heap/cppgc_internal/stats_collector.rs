// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/stats-collector.cc, src/heap/cppgc-internal/stats-collector.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::platform::Platform;
use crate::lib::algorithm::find_ptr___wrap_iter_2;
use crate::lib::atomic::{AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::UniquePtrMetricRecorder;
use crate::lib::vector::VectorAllocationObserver;
use crate::src::base::address_region::New;
use crate::src::base::atomicops::{relaxed_atomic_increment_isize, relaxed_load_isize};
use crate::src::base::platform::time::{TimeBase, TimeDelta, TimeTicks};
use crate::src::copies::lib::algorithm::remove_allocation_observer;
use crate::src::copies::lib::math::abs;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, IsForcedGC};
use crate::src::heap::cppgc_internal::metric_recorder::{
    GCCycle, GCCyclePhases, GCCycleType, MainThreadIncrementalMark, MainThreadIncrementalSweep, MetricRecorder,
    MetricRecorderVtable,
};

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
    pub discarded_bytes: AtomicUsize,
    /// vector to allow fast iteration of observers. Register/Unregisters only
    /// happens on startup/teardown.
    pub allocation_observers: VectorAllocationObserver,
    pub allocation_observer_deleted: bool,
    pub gc_state: GarbageCollectionState,
    /// The event being filled by the current GC cycle between notify_marking_started
    /// and NotifySweepingFinished.
    pub current: StatsCollectorEvent,
    /// The previous GC event which is populated at NotifySweepingFinished.
    pub previous: StatsCollectorEvent,
    pub metric_recorder: UniquePtrMetricRecorder,
    /// |platform| is used by the TRACE_EVENT_* macros.
    pub platform: *mut Platform,
}

impl StatsCollector {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrMetricRecorder::destroy::<(), (), ()>(&raw mut (*this).metric_recorder);
        VectorAllocationObserver::destroy(&raw mut (*this).allocation_observers);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for StatsCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StatsCollector::destroy(this) }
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
pub struct StatsCollectorInternalScope<const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32, T = StatsCollectorScopeId>
{
    pub stats_collector: *mut StatsCollector,
    pub start_time: TimeTicks,
    pub scope_id: T,
}

impl<const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32, T: Copy>
    StatsCollectorInternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>
{
    #[inline]
    pub unsafe fn new(stats_collector: *mut StatsCollector, scope_id: T) -> Self {
        let mut this = Self { stats_collector, start_time: TimeTicks::now(), scope_id };
        Self::start_trace(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: IncreaseScopeTime,
    {
        Self::stop_trace(this);
        <Self as IncreaseScopeTime>::increase_scope_time(this);
    }

    #[inline]
    pub unsafe fn start_trace(this: *mut Self) {
        // Top level scopes that contribute to histogram should always be enabled.
        Self::start_trace_impl(this);
    }

    #[inline]
    pub unsafe fn stop_trace(this: *mut Self) { Self::stop_trace_impl(this); }

    #[inline]
    pub unsafe fn start_trace_impl(this: *mut Self) {}

    #[inline]
    pub unsafe fn stop_trace_impl(this: *mut Self) {}
}

impl StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, { ScopeContext::MutatorThread as u32 }> {
    #[inline]
    pub unsafe fn new_str<Args3: Copy>(
        stats_collector: *mut StatsCollector,
        scope_id: StatsCollectorScopeId,
        args: *const i8,
        args_4: f64,
        args_5: *const i8,
        args_6: Args3,
    ) -> Self {
        let mut this = Self { stats_collector, start_time: TimeTicks::now(), scope_id };
        Self::start_trace_str::<Args3>(&raw mut this, args, args_4, args_5, args_6);
        this
    }

    #[inline]
    pub unsafe fn start_trace_str<Args3: Copy>(
        this: *mut Self,
        args: *const i8,
        args_2: f64,
        args_3: *const i8,
        args_4: Args3,
    ) {
        // Top level scopes that contribute to histogram should always be enabled.
        Self::start_trace_impl_with_k1::<Args3>(this, args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn start_trace_impl_with_k1<Value2: Copy>(
        this: *mut Self,
        _1: *const i8,
        v1: f64,
        _2: *const i8,
        v2: Value2,
    ) {
    }
}

impl<const SCOPE_CATEGORY: u32, T: Copy>
    StatsCollectorInternalScope<{ TraceCategory::Enabled as u32 }, SCOPE_CATEGORY, T>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn decrease_start_time_for_testing(this: *mut Self, delta: TimeDelta) {
        TimeBase::<TimeTicks>::sub_assign(&raw mut (*this).start_time.base, delta);
    }
}

impl<const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32, T: Copy> rt::Destroy
    for StatsCollectorInternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>
where
    StatsCollectorInternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>: IncreaseScopeTime,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollectorInternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>) {
        StatsCollectorInternalScope::<TRACE_CATEGORY, SCOPE_CATEGORY, T>::destroy(this)
    }
}

/// Observer for allocated object size. May e.g. be used to implement heap
/// growing heuristics. Observers may register/unregister observers at any
/// time when being invoked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatsCollectorAllocationObserver {
    pub vptr: *const rt::Table,
}

impl StatsCollectorAllocationObserver {
    /// Called after observing at least
    /// StatsCollector::ALLOCATION_THRESHOLD_BYTES changed bytes through
    /// allocation or explicit free. Reports both, negative and positive
    /// increments, to allow observer to decide whether absolute values or only
    /// the deltas is interesting.
    ///
    /// May trigger GC.
    #[inline]
    pub unsafe fn allocated_object_size_increased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn allocated_object_size_decreased(this: *mut Self, p1: usize) {}

    /// Called when the exact size of allocated object size is known. In
    /// practice, this is after marking when marked bytes == allocated bytes.
    ///
    /// Must not trigger GC synchronously.
    #[inline]
    pub unsafe fn reset_allocated_object_size(this: *mut Self, p1: usize) {}

    /// Called upon allocating/releasing chunks of memory (e.g. pages) that can
    /// contain objects.
    ///
    /// Must not trigger GC.
    #[inline]
    pub unsafe fn allocated_size_increased(this: *mut Self, p1: usize) {}

    #[inline]
    pub unsafe fn allocated_size_decreased(this: *mut Self, p1: usize) {}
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
    pub const fn scope_id(number: u32) -> Self {
        if !matches!(number, 0..=41) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ConcurrentScopeId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn concurrent_scope_id(number: u32) -> Self {
        if !matches!(number, 0..=8) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl StatsCollectorAllocationObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const STATS_COLLECTOR_ALLOCATION_OBSERVER_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static STATS_COLLECTOR_ALLOCATION_OBSERVER_VTABLE: rt::Const<
    (rt::VTable<StatsCollectorAllocationObserverVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatsCollectorAllocationObserverVtable {
        allocated_object_size_increased: StatsCollectorAllocationObserver::allocated_object_size_increased,
        allocated_object_size_decreased: StatsCollectorAllocationObserver::allocated_object_size_decreased,
        reset_allocated_object_size: StatsCollectorAllocationObserver::reset_allocated_object_size,
        allocated_size_increased: StatsCollectorAllocationObserver::allocated_size_increased,
        allocated_size_decreased: StatsCollectorAllocationObserver::allocated_size_decreased,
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
    pub unsafe fn get_previous_event_for_testing(this: *const Self) -> *const StatsCollectorEvent {
        &raw const (*this).previous
    }

    #[inline]
    pub unsafe fn set_metric_recorder(this: *mut Self, mut histogram_recorder: UniquePtrMetricRecorder) {
        let _histogram_recorder = rt::guard(&raw mut histogram_recorder);
        UniquePtrMetricRecorder::assign_move::<(), ()>(&raw mut (*this).metric_recorder, &raw mut histogram_recorder);
    }

    #[inline]
    pub unsafe fn get_metric_recorder(this: *const Self) -> *mut MetricRecorder { (*this).metric_recorder.get() }
}

impl rt::Destroy for StatsCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatsCollector) { StatsCollector::destroy(this) }
}

pub type StatsCollectorInternalScopeDisabled = StatsCollectorInternalScope<
    { TraceCategory::Disabled as u32 },
    { ScopeContext::ConcurrentThread as u32 },
    ConcurrentScopeId,
>;

pub type StatsCollectorInternalScopeEnabled = StatsCollectorInternalScope<
    { TraceCategory::Enabled as u32 },
    { ScopeContext::ConcurrentThread as u32 },
    ConcurrentScopeId,
>;

impl<T: Copy, const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32> New<*mut StatsCollector, T>
    for StatsCollectorInternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>
{
    #[inline(always)]
    unsafe fn new(stats_collector: *mut StatsCollector, scope_id: T) -> Self {
        StatsCollectorInternalScope::<TRACE_CATEGORY, SCOPE_CATEGORY, T>::new(stats_collector, scope_id)
    }
}

impl<const TRACE_CATEGORY: u32, const SCOPE_CATEGORY: u32, T: Copy> Destroy<(), (), (), 0, 0, 0>
    for StatsCollectorInternalScope<TRACE_CATEGORY, SCOPE_CATEGORY, T>
where
    Self: IncreaseScopeTime,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        StatsCollectorInternalScope::<TRACE_CATEGORY, SCOPE_CATEGORY, T>::destroy(this)
    }
}

impl StatsCollector {
    /// Invokes |callback| for all registered observers.
    pub unsafe fn for_all_allocation_observers<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        // Iterate using indices to allow push_back() of new observers.
        let mut i: usize = 0;
        while i < VectorAllocationObserver::size(&raw const (*this).allocation_observers) {
            let observer = *VectorAllocationObserver::index(&raw mut (*this).allocation_observers, i);
            if !observer.is_null() {
                <Callback as Call>::call(&raw const callback, observer);
            }
            i += 1;
        }
        if (*this).allocation_observer_deleted {
            VectorAllocationObserver::erase_wrap_iter(
                &raw mut (*this).allocation_observers,
                __wrap_iter::<*const *mut StatsCollectorAllocationObserver>::from_ptr(remove_allocation_observer(
                    VectorAllocationObserver::begin(&raw mut (*this).allocation_observers),
                    VectorAllocationObserver::end(&raw mut (*this).allocation_observers),
                    &std::ptr::null_mut::<rt::c_void>(),
                )),
                __wrap_iter::<*const *mut StatsCollectorAllocationObserver>::from_ptr(VectorAllocationObserver::end(
                    &raw mut (*this).allocation_observers,
                )),
            );
            (*this).allocation_observer_deleted = false;
        }
    }
}

impl<const TRACE_CATEGORY: u32>
    StatsCollectorInternalScope<TRACE_CATEGORY, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>
{
    #[inline]
    pub unsafe fn increase_scope_time(this: *mut Self) {
        // Only record top level scopes.
        if (*this).scope_id as i32
            >= if ScopeContext::ConcurrentThread == ScopeContext::MutatorThread {
                StatsCollectorScopeId::NumHistogramScopeIds as i32
            } else {
                ConcurrentScopeId::NumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time = TimeTicks::now().base.sub((*this).start_time);
        if ScopeContext::ConcurrentThread == ScopeContext::MutatorThread {
            TimeDelta::add_assign(
                (&raw mut (*(*this).stats_collector).current.scope_data as *mut TimeDelta)
                    .offset((*this).scope_id as isize),
                time,
            );
            (*(*this).stats_collector).metric_recorder.to_bool();
            return;
        }
        // scope_category == StatsCollector::ScopeContext::ConcurrentThread
        let us = TimeDelta::in_microseconds(&raw const time);
        relaxed_atomic_increment_isize(
            (&raw mut (*(*this).stats_collector).current.concurrent_scope_data as *mut isize)
                .offset((*this).scope_id as isize),
            us,
        );
    }
}

pub trait IncreaseScopeTime: Sized {
    unsafe fn increase_scope_time(this: *mut Self);
}

impl<const TRACE_CATEGORY: u32> StatsCollectorInternalScope<TRACE_CATEGORY, { ScopeContext::MutatorThread as u32 }> {
    #[inline]
    pub unsafe fn increase_scope_time_2(this: *mut Self) {
        // Only record top level scopes.
        if (*this).scope_id as i32
            >= if ScopeContext::MutatorThread == ScopeContext::MutatorThread {
                StatsCollectorScopeId::NumHistogramScopeIds as i32
            } else {
                ConcurrentScopeId::NumHistogramConcurrentScopeIds as i32
            }
        {
            return;
        }
        let time = TimeTicks::now().base.sub((*this).start_time);
        if ScopeContext::MutatorThread == ScopeContext::MutatorThread {
            TimeDelta::add_assign(
                (&raw mut (*(*this).stats_collector).current.scope_data as *mut TimeDelta)
                    .offset((*this).scope_id as isize),
                time,
            );
            if (*(*this).stats_collector).metric_recorder.to_bool() {
                StatsCollector::record_histogram_sample((*this).stats_collector, (*this).scope_id, time);
            }
            return;
        }
        // scope_category == StatsCollector::ScopeContext::ConcurrentThread
        let us = TimeDelta::in_microseconds(&raw const time);
        relaxed_atomic_increment_isize(
            (&raw mut (*(*this).stats_collector).current.concurrent_scope_data as *mut isize)
                .offset((*this).scope_id as isize),
            us,
        );
    }
}

impl<const TRACE_CATEGORY: u32> IncreaseScopeTime
    for StatsCollectorInternalScope<TRACE_CATEGORY, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>
{
    #[inline(always)]
    unsafe fn increase_scope_time(this: *mut Self) {
        StatsCollectorInternalScope::<TRACE_CATEGORY, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>::increase_scope_time(this)
    }
}

impl<const TRACE_CATEGORY: u32> IncreaseScopeTime
    for StatsCollectorInternalScope<TRACE_CATEGORY, { ScopeContext::MutatorThread as u32 }>
{
    #[inline(always)]
    unsafe fn increase_scope_time(this: *mut Self) {
        <StatsCollectorInternalScope<TRACE_CATEGORY, { ScopeContext::MutatorThread as u32 }>>::increase_scope_time_2(
            this,
        )
    }
}

pub trait ConstructCopy<T>: Sized {
    unsafe fn construct_copy(this: *mut Self, p1: T);
}

impl StatsCollector {
    pub unsafe fn construct(this: *mut Self, platform: *mut Platform) {
        (*this).allocated_bytes_since_end_of_marking = 0;
        (*this).time_of_last_end_of_marking = TimeTicks::now();
        (*this).allocated_bytes_since_safepoint = 0;
        (*this).explicitly_freed_bytes_since_safepoint = 0;
        (*this).marked_bytes_so_far = 0;
        (*this).memory_allocated_bytes = 0;
        (*this).memory_freed_bytes_since_end_of_marking = 0;
        (*this).discarded_bytes = AtomicUsize::from_d(0);
        (*this).allocation_observers = VectorAllocationObserver::new();
        (*this).allocation_observer_deleted = false;
        (*this).gc_state = GarbageCollectionState::NotRunning;
        StatsCollectorEvent::construct(&raw mut (*this).current);
        StatsCollectorEvent::construct(&raw mut (*this).previous);
        (*this).metric_recorder = UniquePtrMetricRecorder::new();
        (*this).platform = platform;
    }
}

impl ConstructCopy<*mut Platform> for StatsCollector {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, platform: *mut Platform) { StatsCollector::construct(this, platform) }
}

impl StatsCollector {
    pub unsafe fn register_observer(this: *mut Self, observer: *mut StatsCollectorAllocationObserver) {
        VectorAllocationObserver::push_back(&raw mut (*this).allocation_observers, observer);
    }

    pub unsafe fn unregister_observer(this: *mut Self, observer: *mut StatsCollectorAllocationObserver) {
        let it = find_ptr___wrap_iter_2::<
            *mut *mut StatsCollectorAllocationObserver,
            *mut StatsCollectorAllocationObserver,
            *mut StatsCollectorAllocationObserver,
        >(
            VectorAllocationObserver::begin(&raw mut (*this).allocation_observers),
            VectorAllocationObserver::end(&raw mut (*this).allocation_observers),
            &raw const observer,
        );
        *it.deref() = std::ptr::null_mut::<StatsCollectorAllocationObserver>();
        (*this).allocation_observer_deleted = true;
    }

    pub unsafe fn notify_allocation(this: *mut Self, bytes: usize) {
        // The current GC may not have been started. This is ok as recording considers
        // the whole time range between garbage collections.
        (*this).allocated_bytes_since_safepoint = (*this).allocated_bytes_since_safepoint.wrapping_add(bytes as isize);
    }

    pub unsafe fn notify_explicit_free(this: *mut Self, bytes: usize) {
        // See IncreaseAllocatedObjectSize for lifetime of the counter.
        (*this).explicitly_freed_bytes_since_safepoint =
            (*this).explicitly_freed_bytes_since_safepoint.wrapping_add(bytes as isize);
    }

    /// Safepoints should only be invoked when garbage collections are possible.
    /// This is necessary as increments and decrements are reported as close to
    /// their actual allocation/reclamation as possible.
    pub unsafe fn notify_safe_point_for_conservative_collection(this: *mut Self) {
        if abs((*this).allocated_bytes_since_safepoint.wrapping_sub((*this).explicitly_freed_bytes_since_safepoint))
            >= Self::ALLOCATION_THRESHOLD_BYTES as isize
        {
            Self::allocated_object_size_safepoint_impl(this);
        }
    }

    pub unsafe fn notify_safe_point_for_testing(this: *mut Self) { Self::allocated_object_size_safepoint_impl(this); }

    pub unsafe fn allocated_object_size_safepoint_impl(this: *mut Self) {
        (*this).allocated_bytes_since_end_of_marking = (*this).allocated_bytes_since_end_of_marking.wrapping_add(
            (*this).allocated_bytes_since_safepoint.wrapping_sub((*this).explicitly_freed_bytes_since_safepoint),
        );
        // Save the epoch to avoid clearing counters when a GC happened, see below.
        let saved_epoch = (*this).current.epoch;
        // These observer methods may start or finalize GC. In case they trigger a
        // final GC pause, the delta counters are reset there and the following
        // observer calls are called with '0' updates.
        Self::for_all_allocation_observers::<AllocatedObjectSizeSafepointImplClosure>(
            this,
            AllocatedObjectSizeSafepointImplClosure { this_: this },
        );
        // Only clear the counters when no garbage collection happened. In case of a
        // garbage collection in the callbacks, the counters have been cleared by
        // `NotifyMarkingFinished()`. In addition, atomic sweeping may have already
        // allocated new memory which would be dropped from accounting in case
        // of clearing here.
        if saved_epoch == (*this).current.epoch {
            (*this).allocated_bytes_since_safepoint = 0;
            (*this).explicitly_freed_bytes_since_safepoint = 0;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatedObjectSizeSafepointImplClosure {
    pub this_: *mut StatsCollector,
}

impl AllocatedObjectSizeSafepointImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        // Recompute delta here so that a GC finalization is able to clear the
        // delta for other observer calls.
        let delta = (*(*this).this_)
            .allocated_bytes_since_safepoint
            .wrapping_sub((*(*this).this_).explicitly_freed_bytes_since_safepoint);
        if delta < 0 {
            ((**(observer as *const *const StatsCollectorAllocationObserverVtable)).allocated_object_size_decreased)(
                observer,
                delta.wrapping_neg() as usize,
            );
        } else {
            ((**(observer as *const *const StatsCollectorAllocationObserverVtable)).allocated_object_size_increased)(
                observer,
                delta as usize,
            );
        }
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver);
}

impl Call for AllocatedObjectSizeSafepointImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        AllocatedObjectSizeSafepointImplClosure::call(this, observer)
    }
}

impl StatsCollectorEvent {
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).scope_data as *mut TimeDelta,
            rt::len(&raw const (*this).scope_data),
            |e_1| *e_1 = TimeDelta::new(),
        );
        (*this).concurrent_scope_data = [0; ConcurrentScopeId::NumHistogramConcurrentScopeIds as usize];
        (*this).epoch = usize::MAX;
        (*this).collection_type = CollectionType::Major;
        (*this).marking_type = HeapMarkingType::Atomic;
        (*this).sweeping_type = HeapSweepingType::Atomic;
        (*this).is_forced_gc = IsForcedGC::NotForced;
        (*this).marked_bytes = 0;
        (*this).object_size_before_sweep_bytes = usize::MAX;
        (*this).memory_size_before_sweep_bytes = usize::MAX;
        (*this).epoch = AtomicBaseTrue::<usize>::fetch_add(
            EPOCH_COUNTER.p() as *mut AtomicBaseTrue<usize>,
            1,
            MEMORY_ORDER_SEQ_CST,
        );
    }
}

pub static EPOCH_COUNTER: rt::Global<AtomicUsize> = rt::Global::zeroed();

impl StatsCollector {
    /// Indicates a new garbage collection cycle. The phase is optional and is only
    /// used for major GC when generational GC is enabled.
    pub unsafe fn notify_unmarking_started(this: *mut Self, collection_type: CollectionType) {
        (*this).gc_state = GarbageCollectionState::Unmarking;
    }

    /// Indicates a new minor garbage collection cycle or a major, if generational
    /// GC is not enabled.
    pub unsafe fn notify_marking_started(
        this: *mut Self,
        collection_type: CollectionType,
        marking_type: HeapMarkingType,
        is_forced_gc: IsForcedGC,
    ) {
        (*this).current.collection_type = collection_type;
        (*this).current.is_forced_gc = is_forced_gc;
        (*this).current.marking_type = marking_type;
        (*this).gc_state = GarbageCollectionState::Marking;
    }

    /// Indicates that marking of the current garbage collection cycle is
    /// completed.
    pub unsafe fn notify_marking_completed(this: *mut Self, marked_bytes: usize) {
        (*this).gc_state = GarbageCollectionState::Sweeping;
        (*this).current.marked_bytes = marked_bytes;
        (*this).current.object_size_before_sweep_bytes = (*this)
            .marked_bytes_so_far
            .wrapping_add((*this).allocated_bytes_since_end_of_marking as usize)
            .wrapping_add((*this).allocated_bytes_since_safepoint as usize)
            .wrapping_sub((*this).explicitly_freed_bytes_since_safepoint as usize);
        (*this).allocated_bytes_since_safepoint = 0;
        (*this).explicitly_freed_bytes_since_safepoint = 0;
        if matches!((*this).current.collection_type, CollectionType::Major) {
            (*this).marked_bytes_so_far = 0;
        }
        (*this).marked_bytes_so_far = (*this).marked_bytes_so_far.wrapping_add(marked_bytes);
        (*this).memory_allocated_bytes =
            (*this).memory_allocated_bytes.wrapping_sub((*this).memory_freed_bytes_since_end_of_marking);
        (*this).current.memory_size_before_sweep_bytes = (*this).memory_allocated_bytes as usize;
        (*this).memory_freed_bytes_since_end_of_marking = 0;
        Self::for_all_allocation_observers::<NotifyMarkingCompletedClosure>(
            this,
            NotifyMarkingCompletedClosure { this_: this },
        );
        // HeapGrowing would use the below fields to estimate allocation rate during
        // execution of reset_allocated_object_size.
        (*this).allocated_bytes_since_end_of_marking = 0;
        (*this).time_of_last_end_of_marking = TimeTicks::now();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotifyMarkingCompletedClosure {
    pub this_: *mut StatsCollector,
}

impl NotifyMarkingCompletedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        ((**(observer as *const *const StatsCollectorAllocationObserverVtable)).reset_allocated_object_size)(
            observer,
            (*(*this).this_).marked_bytes_so_far,
        );
    }
}

impl Call for NotifyMarkingCompletedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        NotifyMarkingCompletedClosure::call(this, observer)
    }
}

impl StatsCollector {
    pub unsafe fn get_recent_allocation_speed_in_bytes_per_ms(this: *const Self) -> f64 {
        let current_time = TimeTicks::now();
        if (*this).time_of_last_end_of_marking.base.eq(current_time.base) {
            return 0.0;
        }
        (*this).allocated_bytes_since_end_of_marking as f64
            / TimeDelta::in_milliseconds_f(&current_time.base.sub((*this).time_of_last_end_of_marking))
    }
}

pub unsafe fn sum_phases(phases: *const GCCyclePhases) -> isize {
    (*phases)
        .base
        .mark_duration_us
        .wrapping_add((*phases).weak_duration_us)
        .wrapping_add((*phases).compact_duration_us)
        .wrapping_add((*phases).base.sweep_duration_us)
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
    (*event).type_ = if matches!(type_, CollectionType::Major) { GCCycleType::Major } else { GCCycleType::Minor };
    // MainThread.Incremental:
    (*event).main_thread_incremental.mark_duration_us =
        if !matches!(marking_type, HeapMarkingType::Atomic) { incremental_mark_us } else { -1 };
    (*event).main_thread_incremental.sweep_duration_us =
        if !matches!(sweeping_type, HeapSweepingType::Atomic) { incremental_sweep_us } else { -1 };
    // MainThread.atomic:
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
        // Here, sum_phases(event.main_thread) or even sum_phases(event.total) can be
        // zero if the clock resolution is not small enough and the entire GC was
        // very short, so the timed value was zero. This appears to happen on
        // Windows, see crbug.com/1338256 and crbug.com/1339180. In this case, we
        // are only here if the number of freed bytes is nonzero and the division
        // below produces an infinite value.
        (*event).efficiency_in_bytes_per_us =
            (*event).objects.freed_bytes as f64 / sum_phases(&raw const (*event).total) as f64;
        (*event).main_thread_efficiency_in_bytes_per_us =
            (*event).objects.freed_bytes as f64 / sum_phases(&raw const (*event).main_thread) as f64;
    }
    *event
}

impl StatsCollector {
    /// Indicates the end of a garbage collection cycle. This means that sweeping
    /// is finished at this point.
    pub unsafe fn notify_sweeping_completed(this: *mut Self, sweeping_type: HeapSweepingType) {
        (*this).gc_state = GarbageCollectionState::NotRunning;
        (*this).current.sweeping_type = sweeping_type;
        (*this).previous = (*this).current;
        {
            rt::local!(t = StatsCollectorEvent::construct());
            (*this).current = *t;
        }
        if (*this).metric_recorder.to_bool() {
            // objects_before
            // objects_after
            // objects_freed
            // memory_before
            // memory_after
            // memory_freed
            let event = get_cycle_event_for_metric_recorder(
                (*this).previous.collection_type,
                (*this).previous.marking_type,
                (*this).previous.sweeping_type,
                TimeDelta::in_microseconds(&raw const (*this).previous.scope_data[0]),
                TimeDelta::in_microseconds(&raw const (*this).previous.scope_data[1]),
                TimeDelta::in_microseconds(&raw const (*this).previous.scope_data[2]),
                TimeDelta::in_microseconds(&raw const (*this).previous.scope_data[3]),
                TimeDelta::in_microseconds(&raw const (*this).previous.scope_data[4]),
                TimeDelta::in_microseconds(&raw const (*this).previous.scope_data[5]),
                (*this).previous.concurrent_scope_data[0],
                (*this).previous.concurrent_scope_data[1],
                (*this).previous.object_size_before_sweep_bytes as isize,
                (*this).marked_bytes_so_far as isize,
                (*this).previous.object_size_before_sweep_bytes.wrapping_sub((*this).marked_bytes_so_far) as isize,
                (*this).previous.memory_size_before_sweep_bytes as isize,
                ((*this).previous.memory_size_before_sweep_bytes as isize)
                    .wrapping_sub((*this).memory_freed_bytes_since_end_of_marking),
                (*this).memory_freed_bytes_since_end_of_marking,
            );
            let object = (*this).metric_recorder.arrow();
            ((**(object as *const *const MetricRecorderVtable)).add_main_thread_event)(object, &raw const event);
        }
    }

    pub unsafe fn allocated_memory_size(this: *const Self) -> usize {
        (*this).memory_allocated_bytes.wrapping_sub((*this).memory_freed_bytes_since_end_of_marking) as usize
    }

    /// Size of live objects in bytes  on the heap. Based on the most recent marked
    /// bytes and the bytes allocated since last marking.
    pub unsafe fn allocated_object_size(this: *const Self) -> usize {
        (*this).marked_bytes_so_far.wrapping_add((*this).allocated_bytes_since_end_of_marking as usize)
    }

    /// Returns the overall marked bytes count, i.e. if young generation is
    /// enabled, it returns the accumulated number. Should not be called during
    /// marking.
    pub unsafe fn marked_bytes(this: *const Self) -> usize { (*this).marked_bytes_so_far }

    /// Returns the marked bytes for the current cycle. Should only be called
    /// within GC cycle.
    pub unsafe fn marked_bytes_on_current_cycle(this: *const Self) -> usize { (*this).current.marked_bytes }

    /// Returns the overall duration of the most recent marking phase. Should not
    /// be called during marking.
    pub unsafe fn marking_time(this: *const Self) -> TimeDelta {
        // During sweeping we refer to the current Event as that already holds the
        // correct marking information. In all other phases, the previous event holds
        // the most up-to-date marking information.
        let event: *const StatsCollectorEvent = if matches!((*this).gc_state, GarbageCollectionState::Sweeping) {
            &raw const (*this).current
        } else {
            &raw const (*this).previous
        };
        (*event).scope_data[0]
            .add((*event).scope_data[4])
            .add(TimeDelta::from_microseconds(relaxed_load_isize(&raw const (*event).concurrent_scope_data[0])))
    }

    pub unsafe fn notify_allocated_memory(this: *mut Self, size: isize) {
        (*this).memory_allocated_bytes = (*this).memory_allocated_bytes.wrapping_add(size);
        Self::for_all_allocation_observers::<NotifyAllocatedMemoryClosure>(this, NotifyAllocatedMemoryClosure { size });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotifyAllocatedMemoryClosure {
    pub size: isize,
}

impl NotifyAllocatedMemoryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        ((**(observer as *const *const StatsCollectorAllocationObserverVtable)).allocated_size_increased)(
            observer,
            (*this).size as usize,
        );
    }
}

impl Call for NotifyAllocatedMemoryClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        NotifyAllocatedMemoryClosure::call(this, observer)
    }
}

impl StatsCollector {
    pub unsafe fn notify_freed_memory(this: *mut Self, size: isize) {
        (*this).memory_freed_bytes_since_end_of_marking =
            (*this).memory_freed_bytes_since_end_of_marking.wrapping_add(size);
        Self::for_all_allocation_observers::<NotifyFreedMemoryClosure>(this, NotifyFreedMemoryClosure { size });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotifyFreedMemoryClosure {
    pub size: isize,
}

impl NotifyFreedMemoryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        ((**(observer as *const *const StatsCollectorAllocationObserverVtable)).allocated_size_decreased)(
            observer,
            (*this).size as usize,
        );
    }
}

impl Call for NotifyFreedMemoryClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, observer: *mut StatsCollectorAllocationObserver) {
        NotifyFreedMemoryClosure::call(this, observer)
    }
}

impl StatsCollector {
    pub unsafe fn increment_discarded_memory(this: *mut Self, value: usize) {
        AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).discarded_bytes.base, value, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn decrement_discarded_memory(this: *mut Self, value: usize) {
        AtomicBaseTrue::<usize>::fetch_sub(&raw mut (*this).discarded_bytes.base, value, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn reset_discarded_memory(this: *mut Self) {
        AtomicBaseUsize::store(&raw mut (*this).discarded_bytes.base.base, 0, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn discarded_memory_size(this: *const Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).discarded_bytes.base.base, MEMORY_ORDER_RELAXED)
    }

    pub unsafe fn resident_memory_size(this: *const Self) -> usize {
        let allocated = Self::allocated_memory_size(this);
        let discarded = Self::discarded_memory_size(this);
        allocated.wrapping_sub(discarded)
    }

    pub unsafe fn record_histogram_sample(this: *mut Self, scope_id_: StatsCollectorScopeId, time: TimeDelta) {
        match scope_id_ {
            StatsCollectorScopeId::IncrementalMark => {
                let event = MainThreadIncrementalMark { duration_us: TimeDelta::in_microseconds(&raw const time) };
                let object = (*this).metric_recorder.arrow();
                ((**(object as *const *const MetricRecorderVtable)).add_main_thread_event_2)(object, &raw const event);
            }
            StatsCollectorScopeId::IncrementalSweep => {
                let event = MainThreadIncrementalSweep { duration_us: TimeDelta::in_microseconds(&raw const time) };
                let object = (*this).metric_recorder.arrow();
                ((**(object as *const *const MetricRecorderVtable)).add_main_thread_event_3)(object, &raw const event);
            }
            _ => {}
        }
    }
}
