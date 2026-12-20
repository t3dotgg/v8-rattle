// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marker.cc, src/heap/cppgc-internal/marker.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::HeapMarkingType;
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentRegionBase};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::platform::{Platform, PlatformVtable};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::{JobDelegate, JobHandleVtable, JobTask, Task, TaskPriority, TaskRunner, TaskRunnerVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::memory::{
    UniquePtrIncrementalMarkingSchedule, UniquePtrIncrementalMarkingTask, UniquePtrJobHandle, UniquePtrJobTask,
    UniquePtrTask, UniquePtrWeakCallbackJobTask, make_unique, shared_ptr,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_521_VALUE, SOURCE_LOCATION_IMPL_655_VALUE, source_location};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::builtins::torque_runtime::Construct;
use crate::src::copies::base::logging::cmp_eq_impl_marking_type;
use crate::src::copies::lib::memory::make_unique_incremental_marking_task;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::{Stack, StackVisitor};
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::concurrent_marker::{
    Call, Call_2, Call_3, Call_4, ConcurrentMarker, ConcurrentMarkerBase,
};
use crate::src::heap::cppgc_internal::globals::{AccessMode, KB};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, HeapBaseVtable};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, MarkingStateBase, MutatorMarkingState, drain_worklist_with_predicate,
    drain_worklist_with_predicate_2, dynamically_trace_marked_object,
};
use crate::src::heap::cppgc_internal::marking_visitor::{
    ConservativeMarkingVisitor, MutatorMarkingVisitor, RootMarkingVisitor,
};
use crate::src::heap::cppgc_internal::marking_worklists::{
    ConcurrentMarkingBailoutItem, EphemeronPairItem, ExternalMarkingWorklist, MarkingWorklists, WeakCallbackItem,
};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::process_heap::ProcessGlobalLock;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, ScopeContext, StatsCollector, StatsCollectorAllocationObserver, StatsCollectorInternalScope,
    StatsCollectorInternalScopeEnabled, StatsCollectorScopeId, TraceCategory,
};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;
use crate::src::heap::cppgc_internal::write_barrier::FlagUpdater;
use crate::src::heap::cppgc_js::cpp_heap::UnifiedHeapMarker;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetHeapObjectHeader_2, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2, ne, raw_hash_set,
};

/// Marking algorithm. Example for a valid call sequence creating the marking
/// phase:
/// 1. StartMarking()
/// 2. AdvanceMarkingWithLimits() [Optional, depending on environment.]
/// 3. EnterAtomicPause()
/// 4. AdvanceMarkingWithLimits() [Optional]
/// 5. EnterProcessGlobalAtomicPause()
/// 6. AdvanceMarkingWithLimits()
/// 7. LeaveAtomicPause()
///
/// Alternatively, finish_marking() combines steps 3.-7.
///
/// The marker protects cross-thread roots from being created between 5.-7. This
/// currently requires entering a process-global atomic pause.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase {
    pub vptr: *const rt::Table,
    pub heap: *mut HeapBase,
    pub config: MarkingConfig,
    pub platform: *mut Platform,
    pub foreground_task_runner: shared_ptr<TaskRunner>,
    pub incremental_marking_handle: SingleThreadedHandle,
    pub incremental_marking_allocation_observer: IncrementalMarkingAllocationObserver,
    pub marking_worklists: MarkingWorklists,
    pub mutator_marking_state: MutatorMarkingState,
    pub last_bytes_marked: usize,
    pub is_marking: bool,
    pub main_marking_disabled_for_testing: bool,
    pub visited_cross_thread_persistents_in_atomic_pause: bool,
    pub processed_cross_thread_weakness: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkerBaseWriteBarrierType {
    Dijkstra,
    Steele,
}

/// Pauses concurrent marking if running while this scope is active.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseConcurrentMarkingScope {
    pub marker: *mut MarkerBase,
    pub resume_on_exit: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingAllocationObserver {
    pub base: StatsCollectorAllocationObserver,
    pub marker: *mut MarkerBase,
    pub current_allocated_size: usize,
}

impl IncrementalMarkingAllocationObserver {
    pub const MIN_ALLOCATED_BYTES_PER_STEP: usize = 256 * KB;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingAllocationObserverVtable {
    pub allocated_object_size_increased: unsafe fn(*mut IncrementalMarkingAllocationObserver, usize),
    pub allocated_object_size_decreased: unsafe fn(*mut IncrementalMarkingAllocationObserver, usize),
    pub reset_allocated_object_size: unsafe fn(*mut IncrementalMarkingAllocationObserver, usize),
    pub allocated_size_increased: unsafe fn(*mut IncrementalMarkingAllocationObserver, usize),
    pub allocated_size_decreased: unsafe fn(*mut IncrementalMarkingAllocationObserver, usize),
}

impl MarkerBaseWriteBarrierType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn write_barrier_type(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl MarkerBase {
    #[inline]
    pub unsafe fn to(this: *mut Self) -> *mut UnifiedHeapMarker { this as *mut UnifiedHeapMarker }

    /// Returns the size of the bytes marked in the last invocation of
    /// `advance_marking_with_limits()`.
    #[inline]
    pub unsafe fn last_bytes_marked(this: *const Self) -> usize { (*this).last_bytes_marked }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut HeapBase { (*this).heap }

    #[inline]
    pub unsafe fn visitor(this: *mut Self) -> *mut Visitor {
        ((**(this as *const *const MarkerBaseVtable)).visitor)(this)
    }

    #[inline]
    pub unsafe fn is_marking(this: *const Self) -> bool { (*this).is_marking }

    #[inline]
    pub unsafe fn mutator_marking_state_for_testing(this: *mut Self) -> *mut MutatorMarkingState {
        &raw mut (*this).mutator_marking_state
    }
}

pub static INCREMENTAL_MARKING_ALLOCATION_OBSERVER_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingAllocationObserverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IncrementalMarkingAllocationObserverVtable {
        allocated_object_size_increased: IncrementalMarkingAllocationObserver::allocated_object_size_increased,
        allocated_object_size_decreased: |p0, p1| unsafe {
            StatsCollectorAllocationObserver::allocated_object_size_decreased(
                p0 as *mut StatsCollectorAllocationObserver,
                p1,
            )
        },
        reset_allocated_object_size: |p0, p1| unsafe {
            StatsCollectorAllocationObserver::reset_allocated_object_size(
                p0 as *mut StatsCollectorAllocationObserver,
                p1,
            )
        },
        allocated_size_increased: |p0, p1| unsafe {
            StatsCollectorAllocationObserver::allocated_size_increased(p0 as *mut StatsCollectorAllocationObserver, p1)
        },
        allocated_size_decreased: |p0, p1| unsafe {
            StatsCollectorAllocationObserver::allocated_size_decreased(p0 as *mut StatsCollectorAllocationObserver, p1)
        },
    },
},));

impl MarkerBase {
    pub const MAXIMUM_INCREMENTAL_STEP_DURATION: TimeDelta = TimeDelta { delta: 2000 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBaseVtable {
    pub destroy: unsafe fn(*mut MarkerBase),
    pub delete: unsafe fn(*mut MarkerBase),
    pub visitor: unsafe fn(*mut MarkerBase) -> *mut Visitor,
    pub conservative_visitor: unsafe fn(*mut MarkerBase) -> *mut ConservativeTracingVisitor,
    pub stack_visitor: unsafe fn(*mut MarkerBase) -> *mut StackVisitor,
    pub concurrent_marker: unsafe fn(*mut MarkerBase) -> *mut ConcurrentMarkerBase,
    pub schedule: unsafe fn(*mut MarkerBase) -> *mut IncrementalMarkingSchedule,
    pub schedule_incremental_marking_task: unsafe fn(*mut MarkerBase),
    pub advance_marking_on_allocation_impl: unsafe fn(*mut MarkerBase),
}

pub static MARKER_BASE_VTABLE: rt::Const<(rt::VTable<MarkerBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerBaseVtable {
        destroy: MarkerBase::destroy,
        delete: |p0| unsafe {
            MarkerBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visitor: |p0| rt::pure_virtual(),
        conservative_visitor: |p0| rt::pure_virtual(),
        stack_visitor: |p0| rt::pure_virtual(),
        concurrent_marker: |p0| rt::pure_virtual(),
        schedule: |p0| rt::pure_virtual(),
        schedule_incremental_marking_task: MarkerBase::schedule_incremental_marking_task,
        advance_marking_on_allocation_impl: MarkerBase::advance_marking_on_allocation_impl,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Marker {
    pub base: MarkerBase,
    pub marking_visitor: MutatorMarkingVisitor,
    pub conservative_marking_visitor: ConservativeMarkingVisitor,
    pub schedule: UniquePtrIncrementalMarkingSchedule,
    pub concurrent_marker: ConcurrentMarker,
}

impl Marker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentMarker::destroy(&raw mut (*this).concurrent_marker);
        UniquePtrIncrementalMarkingSchedule::destroy_3(&raw mut (*this).schedule);
        ConservativeMarkingVisitor::destroy(&raw mut (*this).conservative_marking_visitor);
        MutatorMarkingVisitor::destroy(&raw mut (*this).marking_visitor);
        MarkerBase::destroy(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn visitor(this: *mut Self) -> *mut Visitor { &raw mut (*this).marking_visitor.base.base.base }

    #[inline]
    pub unsafe fn conservative_visitor(this: *mut Self) -> *mut ConservativeTracingVisitor {
        &raw mut (*this).conservative_marking_visitor.base_conservative_tracing_visitor
    }

    #[inline]
    pub unsafe fn stack_visitor(this: *mut Self) -> *mut StackVisitor {
        &raw mut (*this).conservative_marking_visitor.base_stack_visitor
    }

    #[inline]
    pub unsafe fn concurrent_marker(this: *mut Self) -> *mut ConcurrentMarkerBase {
        &raw mut (*this).concurrent_marker.base
    }

    #[inline]
    pub unsafe fn schedule(this: *mut Self) -> *mut IncrementalMarkingSchedule { (*this).schedule.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerVtable {
    pub destroy: unsafe fn(*mut Marker),
    pub delete: unsafe fn(*mut Marker),
    pub visitor: unsafe fn(*mut Marker) -> *mut Visitor,
    pub conservative_visitor: unsafe fn(*mut Marker) -> *mut ConservativeTracingVisitor,
    pub stack_visitor: unsafe fn(*mut Marker) -> *mut StackVisitor,
    pub concurrent_marker: unsafe fn(*mut Marker) -> *mut ConcurrentMarkerBase,
    pub schedule: unsafe fn(*mut Marker) -> *mut IncrementalMarkingSchedule,
    pub schedule_incremental_marking_task: unsafe fn(*mut Marker),
    pub advance_marking_on_allocation_impl: unsafe fn(*mut Marker),
}

pub static MARKER_VTABLE: rt::Const<(rt::VTable<MarkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerVtable {
        destroy: Marker::destroy,
        delete: |p0| unsafe {
            Marker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visitor: Marker::visitor,
        conservative_visitor: Marker::conservative_visitor,
        stack_visitor: Marker::stack_visitor,
        concurrent_marker: Marker::concurrent_marker,
        schedule: Marker::schedule,
        schedule_incremental_marking_task: |p0| unsafe {
            MarkerBase::schedule_incremental_marking_task(p0 as *mut MarkerBase)
        },
        advance_marking_on_allocation_impl: |p0| unsafe {
            MarkerBase::advance_marking_on_allocation_impl(p0 as *mut MarkerBase)
        },
    },
},));

impl MarkerBase {
    #[inline]
    pub unsafe fn write_barrier_for_object<const TYPE: i32>(this: *mut Self, header: *mut HeapObjectHeader) {
        // The Dijkstra barrier bails out on marked objects.
        // The Steele barrier marks the object regardless of its current state.
        // It's important to make sure the object is marked here since unmarking
        // below for in construction objects expects a marked object.
        let was_already_marked = !HeapObjectHeader::try_mark_atomic(header);
        if TYPE == MarkerBaseWriteBarrierType::Dijkstra as i32 {
            if was_already_marked {
                return;
            }
        }
        // The barrier fired. Filter out in-construction objects here. This possibly
        // requires unmarking the object again.
        if HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(header) {
            // In construction objects are traced only if they are unmarked. If marking
            // reaches this object again when it is fully constructed, it will re-mark
            // it and tracing it as a previously not fully constructed object would know
            // to bail out.
            HeapObjectHeader::unmark::<{ AccessMode::Atomic as u8 }>(header);
            ExternalMarkingWorklist::push(
                MarkingStateBase::not_fully_constructed_worklist(&raw mut (*this).mutator_marking_state.base.base),
                header,
            );
            return;
        }
        if TYPE == MarkerBaseWriteBarrierType::Dijkstra as i32 || !was_already_marked {
            // Push previously unmarked objects to the write barrier worklist, even for
            // the Steele barrier, since popping from that worklist would also update
            // the marked bytes counter.
            WorklistLocal::<*mut HeapObjectHeader, 64>::push(
                BasicMarkingState::write_barrier_worklist(&raw mut (*this).mutator_marking_state.base),
                header,
            );
        } else {
            WorklistLocal::<*mut HeapObjectHeader, 16>::push(
                MutatorMarkingState::retrace_marked_objects_worklist(&raw mut (*this).mutator_marking_state),
                header,
            );
        }
    }
}

pub unsafe fn enter_incremental_marking_if_needed(config: MarkingConfig, heap: *mut HeapBase) -> bool {
    // Independent of the marking type, we arm the incremental bits. This allows
    // for other systems to push objects onto marking worklists for later
    // processing.
    FlagUpdater::enter();
    HeapBase::set_incremental_marking_in_progress(heap, true);
    matches!(config.marking_type, HeapMarkingType::Incremental | HeapMarkingType::IncrementalAndConcurrent)
}

pub unsafe fn exit_incremental_marking_if_needed(config: MarkingConfig, heap: *mut HeapBase) -> bool {
    FlagUpdater::exit();
    HeapBase::set_incremental_marking_in_progress(heap, false);
    matches!(config.marking_type, HeapMarkingType::Incremental | HeapMarkingType::IncrementalAndConcurrent)
}

pub unsafe fn drain_worklist_with_bytes_and_time_deadline<
    T: Copy,
    const N: u16,
    Callback: Copy,
    const SCOPE_ID: u32,
    const DEADLINE_CHECK_INTERVAL: usize,
>(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut WorklistLocal<T, N>,
    callback: Callback,
) -> bool
where
    Callback: Call_2<T>,
{
    drain_worklist_with_predicate::<
        DrainWorklistWithBytesAndTimeDeadlineClosure<SCOPE_ID, DEADLINE_CHECK_INTERVAL, WorklistLocal<T, N>, Callback>,
        DrainWorklistWithBytesAndTimeDeadlineClosure_2<
            SCOPE_ID,
            DEADLINE_CHECK_INTERVAL,
            WorklistLocal<T, N>,
            Callback,
        >,
        T,
        N,
        Callback,
        { ScopeContext::MutatorThread as u32 },
        StatsCollectorScopeId,
        DEADLINE_CHECK_INTERVAL,
    >(
        DrainWorklistWithBytesAndTimeDeadlineClosure::<
            SCOPE_ID,
            DEADLINE_CHECK_INTERVAL,
            WorklistLocal<T, N>,
            Callback,
        > {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
            _of: std::marker::PhantomData,
        },
        DrainWorklistWithBytesAndTimeDeadlineClosure_2::<
            SCOPE_ID,
            DEADLINE_CHECK_INTERVAL,
            WorklistLocal<T, N>,
            Callback,
        > {
            stats_collector,
            _of: std::marker::PhantomData,
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_bytes_and_time_deadline_150<const N: u16, Callback: Copy, const SCOPE_ID: u32>(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut WorklistLocal<*mut HeapObjectHeader, N>,
    callback: Callback,
) -> bool
where
    Callback: Call,
{
    drain_worklist_with_predicate_2::<
        DrainWorklistWithBytesAndTimeDeadlineClosure<SCOPE_ID, 150, WorklistLocal<*mut HeapObjectHeader, N>, Callback>,
        DrainWorklistWithBytesAndTimeDeadlineClosure_2<
            SCOPE_ID,
            150,
            WorklistLocal<*mut HeapObjectHeader, N>,
            Callback,
        >,
        N,
        Callback,
        { ScopeContext::MutatorThread as u32 },
        StatsCollectorScopeId,
        150,
    >(
        DrainWorklistWithBytesAndTimeDeadlineClosure::<
            SCOPE_ID,
            150,
            WorklistLocal<*mut HeapObjectHeader, N>,
            Callback,
        > {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
            _of: std::marker::PhantomData,
        },
        DrainWorklistWithBytesAndTimeDeadlineClosure_2::<
            SCOPE_ID,
            150,
            WorklistLocal<*mut HeapObjectHeader, N>,
            Callback,
        > {
            stats_collector,
            _of: std::marker::PhantomData,
        },
        worklist_local,
        callback,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadlineClosure<
    const SCOPE_ID: u32,
    const DEADLINE_CHECK_INTERVAL: usize,
    WorklistLocal,
    Callback,
> {
    pub marking_state: *mut BasicMarkingState,
    pub marked_bytes_deadline: usize,
    pub time_deadline: TimeTicks,
    pub _of: std::marker::PhantomData<(WorklistLocal, Callback)>,
}

impl<const SCOPE_ID: u32, const DEADLINE_CHECK_INTERVAL: usize, T: Copy, const N: u16, Callback: Copy>
    DrainWorklistWithBytesAndTimeDeadlineClosure<SCOPE_ID, DEADLINE_CHECK_INTERVAL, WorklistLocal<T, N>, Callback>
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        (*this).marked_bytes_deadline <= BasicMarkingState::marked_bytes((*this).marking_state)
            || le_2(
                {
                    let a = TimeTicks::now().base;
                    (*this).time_deadline.base.cmp(a)
                },
                CmpUnspecifiedParam { _empty: 0 },
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadlineClosure_2<
    const SCOPE_ID: u32,
    const DEADLINE_CHECK_INTERVAL: usize,
    WorklistLocal,
    Callback,
> {
    pub stats_collector: *mut StatsCollector,
    pub _of: std::marker::PhantomData<(WorklistLocal, Callback)>,
}

impl<const SCOPE_ID: u32, const DEADLINE_CHECK_INTERVAL: usize, T: Copy, const N: u16, Callback: Copy>
    DrainWorklistWithBytesAndTimeDeadlineClosure_2<SCOPE_ID, DEADLINE_CHECK_INTERVAL, WorklistLocal<T, N>, Callback>
{
    #[inline]
    pub unsafe fn call(
        ret: *mut StatsCollectorInternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >,
        this: *const Self,
    ) {
        *ret = <StatsCollectorInternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>>::new((*this).stats_collector, StatsCollectorScopeId::scope_id(SCOPE_ID));
    }
}

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessWriteBarrierWorklist =
    DrainWorklistWithBytesAndTimeDeadlineClosure<
        { StatsCollectorScopeId::MarkProcessWriteBarrierWorklist as u32 },
        150,
        WorklistLocal<*mut HeapObjectHeader, 64>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_5,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessNotFullyconstructedWorklist =
    DrainWorklistWithBytesAndTimeDeadlineClosure<
        { StatsCollectorScopeId::MarkProcessNotFullyconstructedWorklist as u32 },
        150,
        WorklistLocal<*mut HeapObjectHeader, 16>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_4,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessRetraceWorklist =
    DrainWorklistWithBytesAndTimeDeadlineClosure<
        { StatsCollectorScopeId::MarkProcessRetraceWorklist as u32 },
        150,
        WorklistLocal<*mut HeapObjectHeader, 16>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_6,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessBailOutObjects =
    DrainWorklistWithBytesAndTimeDeadlineClosure<
        { StatsCollectorScopeId::MarkProcessBailOutObjects as u32 },
        30,
        WorklistLocal<ConcurrentMarkingBailoutItem, 64>,
        MarkerBaseProcessWorklistsWithDeadlineClosure,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessMarkingWorklist =
    DrainWorklistWithBytesAndTimeDeadlineClosure<
        { StatsCollectorScopeId::MarkProcessMarkingWorklist as u32 },
        150,
        WorklistLocal<TraceDescriptor, 512>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_2,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessEphemerons =
    DrainWorklistWithBytesAndTimeDeadlineClosure<
        { StatsCollectorScopeId::MarkProcessEphemerons as u32 },
        150,
        WorklistLocal<EphemeronPairItem, 64>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_3,
    >;

impl<const SCOPE_ID: u32, const DEADLINE_CHECK_INTERVAL: usize, T: Copy, const N: u16, Callback: Copy> Call_3
    for DrainWorklistWithBytesAndTimeDeadlineClosure<SCOPE_ID, DEADLINE_CHECK_INTERVAL, WorklistLocal<T, N>, Callback>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool {
        DrainWorklistWithBytesAndTimeDeadlineClosure::<SCOPE_ID, DEADLINE_CHECK_INTERVAL, WorklistLocal<T, N>, Callback>::call(this)
    }
}

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessEphemerons_2 =
    DrainWorklistWithBytesAndTimeDeadlineClosure_2<
        { StatsCollectorScopeId::MarkProcessEphemerons as u32 },
        150,
        WorklistLocal<EphemeronPairItem, 64>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_3,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessMarkingWorklist_2 =
    DrainWorklistWithBytesAndTimeDeadlineClosure_2<
        { StatsCollectorScopeId::MarkProcessMarkingWorklist as u32 },
        150,
        WorklistLocal<TraceDescriptor, 512>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_2,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessWriteBarrierWorklist_2 =
    DrainWorklistWithBytesAndTimeDeadlineClosure_2<
        { StatsCollectorScopeId::MarkProcessWriteBarrierWorklist as u32 },
        150,
        WorklistLocal<*mut HeapObjectHeader, 64>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_5,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessRetraceWorklist_2 =
    DrainWorklistWithBytesAndTimeDeadlineClosure_2<
        { StatsCollectorScopeId::MarkProcessRetraceWorklist as u32 },
        150,
        WorklistLocal<*mut HeapObjectHeader, 16>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_6,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessNotFullyconstructedWorklist_2 =
    DrainWorklistWithBytesAndTimeDeadlineClosure_2<
        { StatsCollectorScopeId::MarkProcessNotFullyconstructedWorklist as u32 },
        150,
        WorklistLocal<*mut HeapObjectHeader, 16>,
        MarkerBaseProcessWorklistsWithDeadlineClosure_4,
    >;

pub type DrainWorklistWithBytesAndTimeDeadlineClosureMarkProcessBailOutObjects_2 =
    DrainWorklistWithBytesAndTimeDeadlineClosure_2<
        { StatsCollectorScopeId::MarkProcessBailOutObjects as u32 },
        30,
        WorklistLocal<ConcurrentMarkingBailoutItem, 64>,
        MarkerBaseProcessWorklistsWithDeadlineClosure,
    >;

impl<const SCOPE_ID: u32, const DEADLINE_CHECK_INTERVAL: usize, T: Copy, const N: u16, Callback: Copy>
    Call_4<{ ScopeContext::MutatorThread as u32 }, StatsCollectorScopeId>
    for DrainWorklistWithBytesAndTimeDeadlineClosure_2<SCOPE_ID, DEADLINE_CHECK_INTERVAL, WorklistLocal<T, N>, Callback>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut StatsCollectorInternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >,
        this: *const Self,
    ) {
        DrainWorklistWithBytesAndTimeDeadlineClosure_2::<SCOPE_ID, DEADLINE_CHECK_INTERVAL, WorklistLocal<T, N>, Callback>::call(ret, this)
    }
}

pub unsafe fn get_next_incremental_step_duration(
    schedule: *mut IncrementalMarkingSchedule,
    heap: *mut HeapBase,
) -> usize {
    IncrementalMarkingSchedule::get_next_incremental_step_duration(
        schedule,
        StatsCollector::allocated_object_size(HeapBase::stats_collector(heap)),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTask {
    pub base: Task,
    pub marker: *mut MarkerBase,
    pub stack_state: EmbedderStackState,
    /// TODO(chromium:1056170): Change to CancelableTask.
    pub handle: SingleThreadedHandle,
}

impl IncrementalMarkingTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SingleThreadedHandle::destroy(&raw mut (*this).handle);
        Task::destroy(this as *mut Task);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTaskVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTask),
    pub delete: unsafe fn(*mut IncrementalMarkingTask),
    pub run: unsafe fn(*mut IncrementalMarkingTask),
}

pub static INCREMENTAL_MARKING_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingTaskVtable {
            destroy: IncrementalMarkingTask::destroy,
            delete: |p0| unsafe {
                IncrementalMarkingTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: IncrementalMarkingTask::run,
        },
    },));

impl IncrementalMarkingTask {
    pub unsafe fn construct(this: *mut Self, marker: *mut MarkerBase, stack_state: EmbedderStackState) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const INCREMENTAL_MARKING_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker = marker;
        (*this).stack_state = stack_state;
        (*this).handle = SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 });
    }

    pub unsafe fn post(runner: *mut TaskRunner, marker: *mut MarkerBase) -> SingleThreadedHandle {
        // Incremental GC is possible only via the GCInvoker, so getting here
        // guarantees that either non-nestable tasks or conservative stack
        // scanning are supported. This is required so that the incremental
        // task can safely finalize GC if needed.
        let non_nestable_tasks_enabled: bool =
            ((**(runner as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(runner);
        rt::scoped!(
            UniquePtrIncrementalMarkingTask,
            task = make_unique_incremental_marking_task(
                marker,
                if non_nestable_tasks_enabled {
                    EmbedderStackState::NoHeapPointers
                } else {
                    EmbedderStackState::MayContainHeapPointers
                }
            )
        );
        let mut handle = SingleThreadedHandle::new_copy((*task.arrow()).handle);
        let _handle = rt::guard(&raw mut handle);
        if non_nestable_tasks_enabled {
            TaskRunner::post_non_nestable_task(
                runner,
                UniquePtrTask::from_unique_ptr::<UniquePtrIncrementalMarkingTask, Self>(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_655_VALUE.p() }),
            );
        } else {
            TaskRunner::post_task(
                runner,
                UniquePtrTask::from_unique_ptr::<UniquePtrIncrementalMarkingTask, Self>(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_521_VALUE.p() }),
            );
        }
        core::mem::forget(_handle);
        handle
    }

    pub unsafe fn run(this: *mut Self) {
        if (*this).handle.is_canceled() {
            return;
        }
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(MarkerBase::heap((*this).marker)),
            StatsCollectorScopeId::IncrementalMark,
        ));
        if MarkerBase::incremental_marking_step((*this).marker, (*this).stack_state) {
            // Incremental marking is done so should finalize GC.
            let object = MarkerBase::heap((*this).marker);
            ((**(object as *const *const HeapBaseVtable)).finalize_incremental_garbage_collection_if_needed)(
                object,
                (*this).stack_state as i32,
            );
        }
    }
}

impl MarkerBase {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform, config: MarkingConfig) {
        (*this).vptr = &raw const MARKER_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).config = config;
        (*this).platform = platform;
        (*this).foreground_task_runner = Platform::get_foreground_task_runner((*this).platform);
        (*this).incremental_marking_handle = SingleThreadedHandle::new();
        IncrementalMarkingAllocationObserver::construct(&raw mut (*this).incremental_marking_allocation_observer, this);
        MarkingWorklists::construct(&raw mut (*this).marking_worklists);
        MutatorMarkingState::construct(
            &raw mut (*this).mutator_marking_state,
            heap,
            &raw mut (*this).marking_worklists,
            Compactor::compaction_worklists(HeapBase::compactor(heap)),
        );
        (*this).last_bytes_marked = 0;
        (*this).is_marking = false;
        (*this).main_marking_disabled_for_testing = false;
        (*this).visited_cross_thread_persistents_in_atomic_pause = false;
        (*this).processed_cross_thread_weakness = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const MARKER_BASE_VTABLE.0.0.slots as *const rt::Table;
        // The fixed point iteration may have found not-fully-constructed objects.
        // Such objects should have already been found through the stack scan though
        // and should thus already be marked.
        if !ExternalMarkingWorklist::is_empty(MarkingWorklists::not_fully_constructed_worklist(
            &raw mut (*this).marking_worklists,
        )) {
            ExternalMarkingWorklist::clear(MarkingWorklists::not_fully_constructed_worklist(
                &raw mut (*this).marking_worklists,
            ));
        }
        // |discovered_ephemeron_pairs_worklist| may still hold ephemeron pairs with
        // dead keys.
        if !Worklist::<EphemeronPairItem, 64>::is_empty(MarkingWorklists::discovered_ephemeron_pairs_worklist(
            &raw mut (*this).marking_worklists,
        )) {
            Worklist::<EphemeronPairItem, 64>::clear(MarkingWorklists::discovered_ephemeron_pairs_worklist(
                &raw mut (*this).marking_worklists,
            ));
        }
        ExternalMarkingWorklist::clear(MarkingWorklists::weak_containers_worklist(&raw mut (*this).marking_worklists));
        MutatorMarkingState::destroy(&raw mut (*this).mutator_marking_state);
        MarkingWorklists::destroy(&raw mut (*this).marking_worklists);
        SingleThreadedHandle::destroy(&raw mut (*this).incremental_marking_handle);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).foreground_task_runner);
    }
}

impl IncrementalMarkingAllocationObserver {
    pub unsafe fn construct(this: *mut Self, marker: *mut MarkerBase) {
        *(this as *mut StatsCollectorAllocationObserver) = StatsCollectorAllocationObserver::new();
        (*this).base.vptr = &raw const INCREMENTAL_MARKING_ALLOCATION_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker = marker;
        (*this).current_allocated_size = 0;
    }

    pub unsafe fn allocated_object_size_increased(this: *mut Self, delta: usize) {
        (*this).current_allocated_size = (*this).current_allocated_size.wrapping_add(delta);
        if (*this).current_allocated_size > Self::MIN_ALLOCATED_BYTES_PER_STEP {
            MarkerBase::advance_marking_on_allocation((*this).marker);
            (*this).current_allocated_size = 0;
        }
    }
}

impl MarkerBase {
    /// Initialize marking according to the given config. This method will
    /// trigger incremental/concurrent marking if needed.
    pub unsafe fn start_marking(this: *mut Self) {
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            if matches!((*this).config.marking_type, HeapMarkingType::Atomic) {
                StatsCollectorScopeId::AtomicMark
            } else {
                StatsCollectorScopeId::IncrementalMark
            },
        ));
        StatsCollector::notify_marking_started(
            HeapBase::stats_collector(Self::heap(this)),
            (*this).config.collection_type,
            (*this).config.marking_type,
            (*this).config.is_forced_gc,
        );
        (*this).is_marking = true;
        if enter_incremental_marking_if_needed((*this).config, Self::heap(this)) {
            let _inner_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::MarkIncrementalStart,
            ));
            // Performing incremental or concurrent marking.
            IncrementalMarkingSchedule::notify_incremental_marking_start(((**(this
                as *const *const MarkerBaseVtable))
                .schedule)(this));
            // Scanning the stack is expensive so we only do it at the atomic pause.
            Self::visit_local_roots(this, EmbedderStackState::NoHeapPointers);
            ((**(this as *const *const MarkerBaseVtable)).schedule_incremental_marking_task)(this);
            if matches!((*this).config.marking_type, HeapMarkingType::IncrementalAndConcurrent) {
                MutatorMarkingState::publish(&raw mut (*this).mutator_marking_state);
                ConcurrentMarkerBase::start(((**(this as *const *const MarkerBaseVtable)).concurrent_marker)(this));
            }
            Self::mark_strong_cross_thread_roots(this);
            StatsCollector::register_observer(
                HeapBase::stats_collector(Self::heap(this)),
                &raw mut (*this).incremental_marking_allocation_observer as *mut StatsCollectorAllocationObserver,
            );
        }
    }

    pub unsafe fn handle_not_fully_constructed_objects(this: *mut Self) {
        if matches!((*this).config.stack_state, EmbedderStackState::NoHeapPointers) {
            MutatorMarkingState::flush_not_fully_constructed_objects(&raw mut (*this).mutator_marking_state);
        } else {
            Self::mark_not_fully_constructed_objects(this);
        }
    }

    /// Signals entering the atomic marking pause. The method
    /// - stops incremental/concurrent marking;
    /// - flushes back any in-construction worklists if needed;
    /// - Updates the MarkingConfig if the stack state has changed;
    /// - marks local roots
    pub unsafe fn enter_atomic_pause(this: *mut Self, stack_state: EmbedderStackState) {
        let _top_stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::AtomicMark,
        ));
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::MarkAtomicPrologue,
        ));
        let old_marking_type = (*this).config.marking_type;
        if exit_incremental_marking_if_needed((*this).config, Self::heap(this)) {
            // Cancel remaining incremental tasks. Concurrent marking jobs are left to
            // run in parallel with the atomic pause until the mutator thread runs out
            // of work.
            SingleThreadedHandle::cancel_if_non_empty(&raw mut (*this).incremental_marking_handle);
            StatsCollector::unregister_observer(
                HeapBase::stats_collector(Self::heap(this)),
                &raw mut (*this).incremental_marking_allocation_observer as *mut StatsCollectorAllocationObserver,
            );
        }
        (*this).config.stack_state = stack_state;
        (*this).config.marking_type = HeapMarkingType::Atomic;
        BasicMarkingState::set_in_atomic_pause(&raw mut (*this).mutator_marking_state.base);
        // visit_local_roots() also resets the LABs.
        Self::visit_local_roots(this, (*this).config.stack_state);
        // Early marking of strong cross-thread roots before parallel marking. Helps
        // avoiding long single-threaded marking phases.
        Self::mark_strong_cross_thread_roots(this);
        Self::handle_not_fully_constructed_objects(this);
        if matches!(old_marking_type, HeapMarkingType::IncrementalAndConcurrent) {
            // Start parallel marking.
            MutatorMarkingState::publish(&raw mut (*this).mutator_marking_state);
            let marker: *mut ConcurrentMarkerBase =
                ((**(this as *const *const MarkerBaseVtable)).concurrent_marker)(this);
            if ConcurrentMarkerBase::is_active(marker) {
                ConcurrentMarkerBase::notify_incremental_mutator_step_completed(marker);
            } else {
                ConcurrentMarkerBase::start(marker);
            }
        }
    }

    /// Re-enable concurrent marking assuming it isn't enabled yet in GC cycle.
    pub unsafe fn re_enable_concurrent_marking(this: *mut Self) {
        check!((*this).is_marking, c"is_marking_");
        if matches!((*this).config.marking_type, HeapMarkingType::Atomic) {
            return;
        }
        let _cmp = cmp_eq_impl_marking_type((*this).config.marking_type, HeapMarkingType::Incremental);
        rt::check!(_cmp, v8_fatal, c"config_.marking_type == MarkingConfig::MarkingType::kIncremental");
        (*this).config.marking_type = HeapMarkingType::IncrementalAndConcurrent;
        MutatorMarkingState::publish(&raw mut (*this).mutator_marking_state);
        let marker: *mut ConcurrentMarkerBase = ((**(this as *const *const MarkerBaseVtable)).concurrent_marker)(this);
        check!(!ConcurrentMarkerBase::is_active(marker), c"!marker.IsActive()");
        ConcurrentMarkerBase::start(marker);
        check!(ConcurrentMarkerBase::is_active(marker), c"marker.IsActive()");
    }

    /// Signals leaving the atomic marking pause. This method expects no more
    /// objects to be marked and merely updates marking states if needed.
    pub unsafe fn leave_atomic_pause(this: *mut Self) {
        {
            let _top_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::AtomicMark,
            ));
            let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::MarkAtomicEpilogue,
            ));
            let overall_marked_bytes = BasicMarkingState::marked_bytes(&raw const (*this).mutator_marking_state.base)
                .wrapping_add(ConcurrentMarkerBase::concurrently_marked_bytes(((**(this
                    as *const *const MarkerBaseVtable))
                    .concurrent_marker)(
                    this
                )));
            StatsCollector::notify_marking_completed(HeapBase::stats_collector(Self::heap(this)), overall_marked_bytes);
            (*this).is_marking = false;
        }
        Self::process_weakness(this);
        HeapBase::set_stack_state_of_prev_gc(Self::heap(this), (*this).config.stack_state);
    }

    /// Enters the process-global pause. The phase marks cross-thread roots and
    /// acquires a lock that prevents any cross-thread references from being
    /// created.
    ///
    /// The phase is ended with `leave_atomic_pause()`.
    pub unsafe fn enter_process_global_atomic_pause(this: *mut Self) { Self::visit_cross_thread_roots(this); }

    /// Combines:
    /// - enter_atomic_pause()
    /// - enter_process_global_atomic_pause()
    /// - advance_marking_with_limits()
    /// - process_weakness()
    /// - leave_atomic_pause()
    pub unsafe fn finish_marking(this: *mut Self, stack_state: EmbedderStackState) {
        Self::enter_atomic_pause(this, stack_state);
        Self::enter_process_global_atomic_pause(this);
        {
            let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::AtomicMark,
            ));
            check!(
                Self::advance_marking_with_limits(this, TimeDelta::max(), usize::MAX),
                c"AdvanceMarkingWithLimits(v8::base::TimeDelta::Max(), SIZE_MAX)"
            );
            if Self::join_concurrent_marking_if_needed(this) {
                check!(
                    Self::advance_marking_with_limits(this, TimeDelta::max(), usize::MAX),
                    c"AdvanceMarkingWithLimits(v8::base::TimeDelta::Max(), SIZE_MAX)"
                );
            }
            MutatorMarkingState::publish(&raw mut (*this).mutator_marking_state);
        }
        Self::leave_atomic_pause(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackJobTask {
    pub base: JobTask,
    pub marker: *mut MarkerBase,
    pub callback_worklist: *mut Worklist<WeakCallbackItem, 64>,
    pub broker: *mut LivenessBroker,
}

impl WeakCallbackJobTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(
        marker: *mut MarkerBase,
        callback_worklist: *mut Worklist<WeakCallbackItem, 64>,
        broker: *mut LivenessBroker,
    ) -> Self {
        let mut this = Self { base: JobTask::new(), marker, callback_worklist, broker };
        this.base.vptr = &raw const WEAK_CALLBACK_JOB_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let _stats_scope = rt::scoped(StatsCollectorInternalScopeEnabled::new(
            HeapBase::stats_collector(MarkerBase::heap((*this).marker)),
            ConcurrentScopeId::ConcurrentWeakCallback,
        ));
        rt::scoped!(WorklistLocal<WeakCallbackItem, 64>, local = WorklistLocal::<WeakCallbackItem, 64>::new((*this).callback_worklist));
        let mut item = rt::room!(WeakCallbackItem);
        while WorklistLocal::<WeakCallbackItem, 64>::pop(&raw mut local, &raw mut item) {
            rt::known(item.callback)((*this).broker, item.parameter);
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(this: *const Self, worker_count: usize) -> usize {
        Worklist::<WeakCallbackItem, 64>::size((*this).callback_worklist).wrapping_add(worker_count).min(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackJobTaskVtable {
    pub destroy: unsafe fn(*mut WeakCallbackJobTask),
    pub delete: unsafe fn(*mut WeakCallbackJobTask),
    pub run: unsafe fn(*mut WeakCallbackJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const WeakCallbackJobTask, usize) -> usize,
}

pub static WEAK_CALLBACK_JOB_TASK_VTABLE: rt::Const<(rt::VTable<WeakCallbackJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCallbackJobTaskVtable {
            destroy: WeakCallbackJobTask::destroy,
            delete: |p0| unsafe {
                WeakCallbackJobTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: WeakCallbackJobTask::run,
            get_max_concurrency: WeakCallbackJobTask::get_max_concurrency,
        },
    },));

impl MarkerBase {
    pub unsafe fn process_cross_thread_weakness_if_needed(this: *mut Self) {
        if (*this).processed_cross_thread_weakness {
            return;
        }
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)), StatsCollectorScopeId::AtomicWeak
        ));
        // Weakness callbacks are forbidden from allocating objects.
        rt::object!(
            disallow_gc_scope = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle)
        );
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(&raw mut (*this).mutator_marking_state));
        // Processing cross-thread roots requires taking the global process lock.
        // Process these weak roots first to minimize the time the lock is held.
        ProcessGlobalLock::assert_held();
        check!(
            (*this).visited_cross_thread_persistents_in_atomic_pause,
            c"visited_cross_thread_persistents_in_atomic_pause_"
        );
        CrossThreadPersistentRegion::iterate(
            HeapBase::get_weak_cross_thread_persistent_region(Self::heap(this)),
            &raw mut (*root_marking_visitor).base.base,
        );
        ProcessGlobalLock::unlock();
        (*this).processed_cross_thread_weakness = true;
    }

    pub unsafe fn process_weakness(this: *mut Self) {
        Self::process_cross_thread_weakness_if_needed(this);
        // Weakness callbacks are forbidden from allocating objects.
        rt::object!(
            disallow_gc_scope = DisallowGarbageCollectionScope::construct(&raw mut (*(*this).heap).base_heap_handle)
        );
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)), StatsCollectorScopeId::AtomicWeak
        ));
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(&raw mut (*this).mutator_marking_state));
        // Launch the parallel job before anything else to provide the maximum time
        // slice for processing.
        let mut broker = LivenessBrokerFactory::create();
        rt::scoped!(
            UniquePtrJobHandle,
            job_handle = UniquePtrJobHandle::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        );
        if matches!(HeapBase::marking_support(Self::heap(this)), HeapMarkingType::IncrementalAndConcurrent) {
            UniquePtrJobHandle::assign_move::<(), ()>(
                &raw mut job_handle,
                &mut rt::scoped(((**((*this).platform as *const *const PlatformVtable)).post_job)(
                    (*this).platform,
                    TaskPriority::UserBlocking as u8,
                    rt::same_bytes(UniquePtrJobTask::from_unique_ptr::<
                        UniquePtrWeakCallbackJobTask,
                        WeakCallbackJobTask,
                    >(
                        &mut rt::scoped(make_unique::<WeakCallbackJobTask>(WeakCallbackJobTask::new(
                            this,
                            MarkingWorklists::parallel_weak_callback_worklist(&raw mut (*this).marking_worklists),
                            &raw mut broker,
                        )))
                        .0,
                    )),
                ))
                .0,
            );
        }
        // Process same-thread roots.
        PersistentRegionBase::iterate(
            HeapBase::get_weak_persistent_region(Self::heap(this)) as *mut PersistentRegionBase,
            &raw mut (*root_marking_visitor).base.base,
        );
        // Call weak callbacks on objects that may now be pointing to dead objects.

        if HeapBase::generational_gc_supported(Self::heap(this)) {
            let remembered_set = HeapBase::remembered_set(Self::heap(this));
            if matches!((*this).config.collection_type, CollectionType::Minor) {
                // Custom callbacks assume that untraced pointers point to not yet freed
                // objects. They must make sure that upon callback completion no
                // UntracedMember points to a freed object. This may not hold true if a
                // custom callback for an old object operates with a reference to a young
                // object that was freed on a minor collection cycle. To maintain the
                // invariant that UntracedMembers always point to valid objects, execute
                // custom callbacks for old objects on each minor collection cycle.
                OldToNewRememberedSet::execute_custom_callbacks(remembered_set, broker);
            } else {
                // For major GCs, just release all the remembered weak callbacks.
                OldToNewRememberedSet::release_custom_callbacks(remembered_set);
            }
        }
        {
            // First, process weak container callbacks.
            let _inner_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::WeakContainerCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let collections_local =
                BasicMarkingState::weak_container_callback_worklist(&raw mut (*this).mutator_marking_state.base);
            while WorklistLocal::<WeakCallbackItem, 64>::pop(collections_local, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
            }
        }
        {
            // Then, process custom weak callbacks.
            let _inner_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::CustomCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let custom_callbacks =
                BasicMarkingState::weak_custom_callback_worklist(&raw mut (*this).mutator_marking_state.base);
            while WorklistLocal::<WeakCallbackItem, 16>::pop(custom_callbacks, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
                if HeapBase::generational_gc_supported(Self::heap(this)) {
                    OldToNewRememberedSet::add_weak_callback(HeapBase::remembered_set(Self::heap(this)), item);
                }
            }
        }
        if job_handle.to_bool() {
            let object = job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).join)(object);
        } else {
            let mut item = rt::room!(WeakCallbackItem);
            let local = BasicMarkingState::parallel_weak_callback_worklist(&raw mut (*this).mutator_marking_state.base);
            while WorklistLocal::<WeakCallbackItem, 64>::pop(local, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
            }
        }
        // Weak callbacks should not add any new objects for marking.
    }

    pub unsafe fn visit_local_roots(this: *mut Self, stack_state: EmbedderStackState) {
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::MarkVisitRoots,
        ));
        // Reset LABs before scanning roots. LABs are cleared to allow
        // ObjectStartBitmap handling without considering LABs.
        ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator(Self::heap(this)));
        {
            let _inner_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::MarkVisitPersistents,
            ));
            rt::local!(root_marking_visitor = RootMarkingVisitor::construct(&raw mut (*this).mutator_marking_state));
            PersistentRegionBase::iterate(
                HeapBase::get_strong_persistent_region(Self::heap(this)) as *mut PersistentRegionBase,
                &raw mut (*root_marking_visitor).base.base,
            );
        }
        if !matches!(stack_state, EmbedderStackState::NoHeapPointers) {
            let _stack_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::MarkVisitStack,
            ));
            let object = Self::heap(this);
            Stack::set_marker_if_needed_and_callback_visit_local_roots_closure(
                ((**(object as *const *const HeapBaseVtable)).stack)(object),
                VisitLocalRootsClosure { this_: this },
            );
        }
        if matches!((*this).config.collection_type, CollectionType::Minor) {
            let _inner_stats_scope = rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollectorScopeId::MarkVisitRememberedSets,
            ));
            OldToNewRememberedSet::visit(
                HeapBase::remembered_set(Self::heap(this)),
                ((**(this as *const *const MarkerBaseVtable)).visitor)(this),
                ((**(this as *const *const MarkerBaseVtable)).conservative_visitor)(this),
                &raw mut (*this).mutator_marking_state,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitLocalRootsClosure {
    pub this_: *mut MarkerBase,
}

impl VisitLocalRootsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let object = MarkerBase::heap((*this).this_);
        Stack::iterate_pointers_until_marker(
            ((**(object as *const *const HeapBaseVtable)).stack)(object),
            ((**((*this).this_ as *const *const MarkerBaseVtable)).stack_visitor)((*this).this_),
        );
    }
}

impl MarkerBase {
    pub unsafe fn visit_cross_thread_roots(this: *mut Self) {
        let _inner_stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::MarkVisitCrossThreadPersistents,
        ));
        let _cmp = cmp_eq_impl_marking_type((*this).config.marking_type, HeapMarkingType::Atomic);
        rt::check!(_cmp, v8_fatal, c"config_.marking_type == MarkingConfig::MarkingType::kAtomic");
        check!(
            !(*this).visited_cross_thread_persistents_in_atomic_pause,
            c"!visited_cross_thread_persistents_in_atomic_pause_"
        );
        // Lock guards against changes to {Weak}CrossThreadPersistent handles, that
        // may conflict with marking. E.g., a WeakCrossThreadPersistent may be
        // converted into a CrossThreadPersistent which requires that the handle
        // is either cleared or the object is retained.
        ProcessGlobalLock::lock();
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(&raw mut (*this).mutator_marking_state));
        CrossThreadPersistentRegion::iterate(
            HeapBase::get_strong_cross_thread_persistent_region(Self::heap(this)),
            &raw mut (*root_marking_visitor).base.base,
        );
        (*this).visited_cross_thread_persistents_in_atomic_pause = true;
    }

    pub unsafe fn mark_strong_cross_thread_roots(this: *mut Self) {
        ProcessGlobalLock::lock();
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(&raw mut (*this).mutator_marking_state));
        CrossThreadPersistentRegion::iterate(
            HeapBase::get_strong_cross_thread_persistent_region(Self::heap(this)),
            &raw mut (*root_marking_visitor).base.base,
        );
        ProcessGlobalLock::unlock();
    }

    pub unsafe fn schedule_incremental_marking_task(this: *mut Self) {
        if !(*this).foreground_task_runner.to_bool() || (*this).incremental_marking_handle.to_bool() {
            return;
        }
        SingleThreadedHandle::assign_move(
            &raw mut (*this).incremental_marking_handle,
            &mut rt::scoped(IncrementalMarkingTask::post((*this).foreground_task_runner.get(), this)).0,
        );
    }

    pub unsafe fn incremental_marking_step_for_testing(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        Self::incremental_marking_step(this, stack_state)
    }

    pub unsafe fn incremental_marking_step(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        if matches!(stack_state, EmbedderStackState::NoHeapPointers) {
            MutatorMarkingState::flush_not_fully_constructed_objects(&raw mut (*this).mutator_marking_state);
        }
        (*this).config.stack_state = stack_state;
        let marked_bytes_limit = get_next_incremental_step_duration(
            ((**(this as *const *const MarkerBaseVtable)).schedule)(this),
            (*this).heap,
        );
        Self::advance_marking_with_limits(this, Self::MAXIMUM_INCREMENTAL_STEP_DURATION, marked_bytes_limit)
    }

    pub unsafe fn advance_marking_on_allocation(this: *mut Self) {
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::IncrementalMark,
        ));
        let _nested_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::MarkOnAllocation,
        ));
        ((**(this as *const *const MarkerBaseVtable)).advance_marking_on_allocation_impl)(this);
    }

    pub unsafe fn advance_marking_on_allocation_impl(this: *mut Self) {
        let marked_bytes_limit = get_next_incremental_step_duration(
            ((**(this as *const *const MarkerBaseVtable)).schedule)(this),
            (*this).heap,
        );
        if Self::advance_marking_with_limits(this, Self::MAXIMUM_INCREMENTAL_STEP_DURATION, marked_bytes_limit) {
            // Schedule another incremental task for finalizing without a stack.
            ((**(this as *const *const MarkerBaseVtable)).schedule_incremental_marking_task)(this);
        }
    }

    pub unsafe fn join_concurrent_marking_if_needed(this: *mut Self) -> bool {
        if !matches!((*this).config.marking_type, HeapMarkingType::Atomic)
            || !ConcurrentMarkerBase::join(((**(this as *const *const MarkerBaseVtable)).concurrent_marker)(this))
        {
            return false;
        }
        // Concurrent markers may have pushed some "leftover" in-construction objects
        // after flushing in enter_atomic_pause.
        Self::handle_not_fully_constructed_objects(this);
        true
    }

    pub unsafe fn notify_concurrent_marking_of_work_if_needed(this: *mut Self, priority: TaskPriority) {
        let marker: *mut ConcurrentMarkerBase = ((**(this as *const *const MarkerBaseVtable)).concurrent_marker)(this);
        if ConcurrentMarkerBase::is_active(marker) {
            ConcurrentMarkerBase::notify_of_work_if_needed(marker, priority);
        }
    }

    pub unsafe fn advance_marking_with_limits_epilogue(this: *mut Self) {
        // Epilogue is only needed when marking is not finished.
        ((**(this as *const *const MarkerBaseVtable)).schedule_incremental_marking_task)(this);
        if matches!((*this).config.marking_type, HeapMarkingType::IncrementalAndConcurrent) {
            ConcurrentMarkerBase::notify_incremental_mutator_step_completed(((**(this
                as *const *const MarkerBaseVtable))
                .concurrent_marker)(this));
        }
    }

    /// Makes marking progress. The deadlines are only checked every few objects.
    /// - `max_duration`: A maximum marking duration.
    /// - `marked_bytes_limit`: Only process this many bytes. Ignored for
    ///   processing concurrent bailout objects.
    pub unsafe fn advance_marking_with_limits(
        this: *mut Self,
        max_duration: TimeDelta,
        marked_bytes_limit: usize,
    ) -> bool {
        if (*this).main_marking_disabled_for_testing {
            Self::advance_marking_with_limits_epilogue(this);
            return false;
        }
        let _deadline_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new_str::<usize>(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::MarkTransitiveClosureWithDeadline,
            c"max_duration_ms".as_ptr(),
            TimeDelta::in_milliseconds_f(&raw const max_duration),
            c"max_bytes".as_ptr(),
            marked_bytes_limit,
        ));
        (*this).last_bytes_marked = 0;
        let time_deadline = TimeTicks::now().base.add(max_duration);
        // `process_worklists_with_deadline()` below checks against `marked_bytes()`
        // which are never reset.
        let mut marked_bytes_deadline = marked_bytes_limit
            .wrapping_add(BasicMarkingState::marked_bytes(&raw const (*this).mutator_marking_state.base));
        if marked_bytes_deadline < marked_bytes_limit {
            marked_bytes_deadline = usize::MAX;
        }
        let is_done = Self::process_worklists_with_deadline(this, time_deadline, marked_bytes_deadline);
        (*this).last_bytes_marked =
            BasicMarkingState::recently_marked_bytes(&raw mut (*this).mutator_marking_state.base);
        IncrementalMarkingSchedule::add_mutator_thread_marked_bytes(
            ((**(this as *const *const MarkerBaseVtable)).schedule)(this),
            (*this).last_bytes_marked,
        );
        MutatorMarkingState::publish(&raw mut (*this).mutator_marking_state);
        if !is_done {
            Self::advance_marking_with_limits_epilogue(this);
        }
        is_done
    }

    /// Processes the worklists with given deadlines. The deadlines are only
    /// checked every few objects.
    /// - `time_deadline`: Time deadline that is always respected.
    /// - `marked_bytes_deadline`: Only process this many bytes. Ignored for
    ///   processing concurrent bailout objects.
    pub unsafe fn process_worklists_with_deadline(
        this: *mut Self,
        time_deadline: TimeTicks,
        marked_bytes_deadline: usize,
    ) -> bool {
        let stats_collector = HeapBase::stats_collector(Self::heap(this));
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(stats_collector, StatsCollectorScopeId::MarkTransitiveClosure));
        let mut saved_did_discover_new_ephemeron_pairs = false;
        loop {
            BasicMarkingState::reset_did_discover_new_ephemeron_pairs(&raw mut (*this).mutator_marking_state.base);
            if matches!((*this).config.marking_type, HeapMarkingType::Atomic)
                || IncrementalMarkingSchedule::should_flush_ephemeron_pairs(((**(this
                    as *const *const MarkerBaseVtable))
                    .schedule)(this))
            {
                MutatorMarkingState::flush_discovered_ephemeron_pairs(&raw mut (*this).mutator_marking_state);
            }
            // Bailout objects may be complicated to trace and thus might take longer
            // than other objects. Therefore we reduce the interval between deadline
            // checks to guarantee the deadline is not exceeded. This block also ignores
            // `marked_bytes_deadline` and instead forces marking of bailout objects
            // independent of the actual schedule. We only respect time deadlines here.
            if !drain_worklist_with_bytes_and_time_deadline::<
                ConcurrentMarkingBailoutItem,
                64,
                MarkerBaseProcessWorklistsWithDeadlineClosure,
                { StatsCollectorScopeId::MarkProcessBailOutObjects as u32 },
                30,
            >(
                stats_collector,
                &raw mut (*this).mutator_marking_state.base,
                MARKED_BYTES_DEADLINE_FOR_BAILOUT_OBJECTS,
                time_deadline,
                BasicMarkingState::concurrent_marking_bailout_worklist(&raw mut (*this).mutator_marking_state.base),
                MarkerBaseProcessWorklistsWithDeadlineClosure { this_: this },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline_150::<
                16,
                MarkerBaseProcessWorklistsWithDeadlineClosure_4,
                { StatsCollectorScopeId::MarkProcessNotFullyconstructedWorklist as u32 },
            >(
                stats_collector,
                &raw mut (*this).mutator_marking_state.base,
                marked_bytes_deadline,
                time_deadline,
                BasicMarkingState::previously_not_fully_constructed_worklist(
                    &raw mut (*this).mutator_marking_state.base,
                ),
                MarkerBaseProcessWorklistsWithDeadlineClosure_4 { this_: this },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline::<
                TraceDescriptor,
                512,
                MarkerBaseProcessWorklistsWithDeadlineClosure_2,
                { StatsCollectorScopeId::MarkProcessMarkingWorklist as u32 },
                150,
            >(
                stats_collector,
                &raw mut (*this).mutator_marking_state.base,
                marked_bytes_deadline,
                time_deadline,
                MarkingStateBase::marking_worklist(&raw mut (*this).mutator_marking_state.base.base),
                MarkerBaseProcessWorklistsWithDeadlineClosure_2 { this_: this },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline_150::<
                64,
                MarkerBaseProcessWorklistsWithDeadlineClosure_5,
                { StatsCollectorScopeId::MarkProcessWriteBarrierWorklist as u32 },
            >(
                stats_collector,
                &raw mut (*this).mutator_marking_state.base,
                marked_bytes_deadline,
                time_deadline,
                BasicMarkingState::write_barrier_worklist(&raw mut (*this).mutator_marking_state.base),
                MarkerBaseProcessWorklistsWithDeadlineClosure_5 { this_: this },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline_150::<
                16,
                MarkerBaseProcessWorklistsWithDeadlineClosure_6,
                { StatsCollectorScopeId::MarkProcessRetraceWorklist as u32 },
            >(
                stats_collector,
                &raw mut (*this).mutator_marking_state.base,
                marked_bytes_deadline,
                time_deadline,
                MutatorMarkingState::retrace_marked_objects_worklist(&raw mut (*this).mutator_marking_state),
                MarkerBaseProcessWorklistsWithDeadlineClosure_6 { this_: this },
            ) {
                return false;
            }
            saved_did_discover_new_ephemeron_pairs =
                BasicMarkingState::did_discover_new_ephemeron_pairs(&raw const (*this).mutator_marking_state.base);
            if !drain_worklist_with_bytes_and_time_deadline::<
                EphemeronPairItem,
                64,
                MarkerBaseProcessWorklistsWithDeadlineClosure_3,
                { StatsCollectorScopeId::MarkProcessEphemerons as u32 },
                150,
            >(
                stats_collector,
                &raw mut (*this).mutator_marking_state.base,
                marked_bytes_deadline,
                time_deadline,
                BasicMarkingState::ephemeron_pairs_for_processing_worklist(&raw mut (*this).mutator_marking_state.base),
                MarkerBaseProcessWorklistsWithDeadlineClosure_3 { this_: this },
            ) {
                return false;
            }
            if !(!WorklistLocal::<TraceDescriptor, 512>::is_local_and_global_empty(MarkingStateBase::marking_worklist(
                &raw mut (*this).mutator_marking_state.base.base,
            )) || saved_did_discover_new_ephemeron_pairs)
            {
                break;
            }
        }
        true
    }
}

/// Bailout objects may be complicated to trace and thus might take longer
/// than other objects. Therefore we reduce the interval between deadline
/// checks to guarantee the deadline is not exceeded. This block also ignores
/// `marked_bytes_deadline` and instead forces marking of bailout objects
/// independent of the actual schedule. We only respect time deadlines here.
pub const MARKED_BYTES_DEADLINE_FOR_BAILOUT_OBJECTS: usize = usize::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBaseProcessWorklistsWithDeadlineClosure {
    pub this_: *mut MarkerBase,
}

impl MarkerBaseProcessWorklistsWithDeadlineClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const ConcurrentMarkingBailoutItem) {
        BasicMarkingState::account_marked_bytes_base_page(
            &raw mut (*(*this).this_).mutator_marking_state.base,
            BasePage::from_payload((*item).parameter as *mut rt::c_void),
            (*item).bailedout_size,
        );
        rt::known((*item).callback)(
            ((**((*this).this_ as *const *const MarkerBaseVtable)).visitor)((*this).this_),
            (*item).parameter,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBaseProcessWorklistsWithDeadlineClosure_4 {
    pub this_: *mut MarkerBase,
}

impl MarkerBaseProcessWorklistsWithDeadlineClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::account_marked_bytes(&raw mut (*(*this).this_).mutator_marking_state.base, header);
        dynamically_trace_marked_object::<{ AccessMode::NonAtomic as u8 }>(
            ((**((*this).this_ as *const *const MarkerBaseVtable)).visitor)((*this).this_),
            header,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBaseProcessWorklistsWithDeadlineClosure_2 {
    pub this_: *mut MarkerBase,
}

impl MarkerBaseProcessWorklistsWithDeadlineClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const TraceDescriptor) {
        let header = HeapObjectHeader::from_object_2((*item).base_object_payload);
        BasicMarkingState::account_marked_bytes(&raw mut (*(*this).this_).mutator_marking_state.base, header);
        rt::known((*item).callback)(
            ((**((*this).this_ as *const *const MarkerBaseVtable)).visitor)((*this).this_),
            (*item).base_object_payload,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBaseProcessWorklistsWithDeadlineClosure_5 {
    pub this_: *mut MarkerBase,
}

impl MarkerBaseProcessWorklistsWithDeadlineClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::account_marked_bytes(&raw mut (*(*this).this_).mutator_marking_state.base, header);
        dynamically_trace_marked_object::<{ AccessMode::NonAtomic as u8 }>(
            ((**((*this).this_ as *const *const MarkerBaseVtable)).visitor)((*this).this_),
            header,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBaseProcessWorklistsWithDeadlineClosure_6 {
    pub this_: *mut MarkerBase,
}

impl MarkerBaseProcessWorklistsWithDeadlineClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        // Retracing does not increment marked bytes as the object has
        // already been processed before.
        dynamically_trace_marked_object::<{ AccessMode::NonAtomic as u8 }>(
            ((**((*this).this_ as *const *const MarkerBaseVtable)).visitor)((*this).this_),
            header,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBaseProcessWorklistsWithDeadlineClosure_3 {
    pub this_: *mut MarkerBase,
}

impl MarkerBaseProcessWorklistsWithDeadlineClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const EphemeronPairItem) {
        BasicMarkingState::process_ephemeron(
            &raw mut (*(*this).this_).mutator_marking_state.base,
            (*item).key,
            (*item).value,
            (*item).value_desc,
            ((**((*this).this_ as *const *const MarkerBaseVtable)).visitor)((*this).this_),
        );
    }
}

impl Call_2<ConcurrentMarkingBailoutItem> for MarkerBaseProcessWorklistsWithDeadlineClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, item: *const ConcurrentMarkingBailoutItem) {
        MarkerBaseProcessWorklistsWithDeadlineClosure::call(this, item)
    }
}

impl Call for MarkerBaseProcessWorklistsWithDeadlineClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        MarkerBaseProcessWorklistsWithDeadlineClosure_4::call(this, header)
    }
}

impl Call_2<TraceDescriptor> for MarkerBaseProcessWorklistsWithDeadlineClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, item: *const TraceDescriptor) {
        MarkerBaseProcessWorklistsWithDeadlineClosure_2::call(this, item)
    }
}

impl Call for MarkerBaseProcessWorklistsWithDeadlineClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        MarkerBaseProcessWorklistsWithDeadlineClosure_5::call(this, header)
    }
}

impl Call for MarkerBaseProcessWorklistsWithDeadlineClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        MarkerBaseProcessWorklistsWithDeadlineClosure_6::call(this, header)
    }
}

impl Call_2<EphemeronPairItem> for MarkerBaseProcessWorklistsWithDeadlineClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, item: *const EphemeronPairItem) {
        MarkerBaseProcessWorklistsWithDeadlineClosure_3::call(this, item)
    }
}

impl MarkerBase {
    pub unsafe fn mark_not_fully_constructed_objects(this: *mut Self) {
        // Parallel marking may still be running which is why atomic extraction is
        // required.
        let mut objects = rt::room!(FlatHashSetHeapObjectHeader_2);
        ExternalMarkingWorklist::extract(
            &raw mut objects,
            MarkingStateBase::not_fully_constructed_worklist(&raw mut (*this).mutator_marking_state.base.base),
        );
        let _objects = rt::guard(&raw mut objects);
        if raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::empty(&raw const objects.base) {
            return;
        }
        let _stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollectorScopeId::MarkVisitNotFullyConstructedObjects,
        ));
        let mut begin = raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::begin::<*mut HeapObjectHeader>(
            &raw mut objects.base,
        );
        let end = raw_hash_set::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<*mut HeapObjectHeader>(
            &raw mut objects.base,
        );
        while ne::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(&raw const begin, &raw const end) {
            let object = *RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2::deref(&raw const begin);
            // trace_conservatively_if_needed delegates to either in-construction or
            // fully constructed handling. Both handlers have their own marked bytes
            // accounting and markbit handling (bailout).
            ConservativeTracingVisitor::trace_conservatively_if_needed_heap_object_header(
                ((**(this as *const *const MarkerBaseVtable)).conservative_visitor)(this),
                object,
            );
            RawHashSetIteratorHeapObjectHeaderPtrFlatHashSetPolicy_2::inc(&raw mut begin);
        }
    }

    pub unsafe fn clear_all_worklists_for_testing(this: *mut Self) {
        MarkingWorklists::clear_for_testing(&raw mut (*this).marking_worklists);
        let compaction_worklists = Compactor::compaction_worklists(HeapBase::compactor((*this).heap));
        if !compaction_worklists.is_null() {
            CompactionWorklists::clear_for_testing(compaction_worklists);
        }
    }

    pub unsafe fn set_main_thread_marking_disabled_for_testing(this: *mut Self, value: bool) {
        (*this).main_marking_disabled_for_testing = value;
    }

    pub unsafe fn wait_for_concurrent_marking_for_testing(this: *mut Self) {
        ConcurrentMarkerBase::join(((**(this as *const *const MarkerBaseVtable)).concurrent_marker)(this));
    }
}

impl PauseConcurrentMarkingScope {
    pub unsafe fn construct(this: *mut Self, marker: *mut MarkerBase) {
        (*this).marker = marker;
        (*this).resume_on_exit = ConcurrentMarkerBase::cancel(
            ((**((*this).marker as *const *const MarkerBaseVtable)).concurrent_marker)((*this).marker)
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).resume_on_exit {
            ConcurrentMarkerBase::start(((**((*this).marker as *const *const MarkerBaseVtable)).concurrent_marker)(
                (*this).marker,
            ));
        }
    }
}

impl Marker {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform, config: MarkingConfig) {
        MarkerBase::construct(this as *mut MarkerBase, heap, platform, config);
        (*this).base.vptr = &raw const MARKER_VTABLE.0.0.slots as *const rt::Table;
        MutatorMarkingVisitor::construct(
            &raw mut (*this).marking_visitor,
            heap,
            &raw mut (*this).base.mutator_marking_state,
        );
        ConservativeMarkingVisitor::construct(
            &raw mut (*this).conservative_marking_visitor,
            heap,
            &raw mut (*this).base.mutator_marking_state,
            &raw mut (*this).marking_visitor.base.base.base,
        );
        (*this).schedule = IncrementalMarkingSchedule::create(false);
        ConcurrentMarker::construct(
            &raw mut (*this).concurrent_marker,
            (*this).base.heap,
            &raw mut (*this).base.marking_worklists,
            (*this).schedule.get(),
            (*this).base.platform,
        );
    }
}

impl Construct<HeapBase, *mut Platform, MarkingConfig> for Marker {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform, config: MarkingConfig) {
        Marker::construct(this, heap, platform, config)
    }
}
