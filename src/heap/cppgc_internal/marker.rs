// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marker.cc, src/heap/cppgc-internal/marker.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::HeapMarkingType;
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, Task, TaskPriority, TaskRunner};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::compare::{CmpUnspecifiedParam, le_2};
use crate::lib::memory::{default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_192_VALUE, SOURCE_LOCATION_IMPL_774_VALUE, source_location};
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::memory::make_unique_incremental_marking_task;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_internal::concurrent_marker::{ConcurrentMarker, ConcurrentMarkerBase};
use crate::src::heap::cppgc_internal::globals::{AccessMode, KB};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, MarkingConfig};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, MutatorMarkingState, dynamically_trace_marked_object,
};
use crate::src::heap::cppgc_internal::marking_visitor::{
    ConservativeMarkingVisitor, MutatorMarkingVisitor, RootMarkingVisitor,
};
use crate::src::heap::cppgc_internal::marking_worklists::{
    ConcurrentMarkingBailoutItem, EphemeronPairItem, MarkingWorklists, WeakCallbackItem,
};
use crate::src::heap::cppgc_internal::process_heap::ProcessGlobalLock;
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, InternalScope, ScopeContext, StatsCollector, StatsCollectorAllocationObserver,
    StatsCollectorScopeId, TraceCategory,
};
use crate::src::heap::cppgc_internal::task_handle::{NonEmptyTag, SingleThreadedHandle};
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;
use crate::src::heap::cppgc_internal::write_barrier::FlagUpdater;
use crate::src::heap::cppgc_js::cpp_heap::UnifiedHeapMarker;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetHeapObjectHeader;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::ne_2;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::concurrent_marker::DrainWorklistWithPredicate;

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
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<HeapBase>,
    pub config: MarkingConfig,
    pub platform: Ptr<Platform>,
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
    pub marker: Ptr<MarkerBase>,
    pub resume_on_exit: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingAllocationObserver {
    pub base: StatsCollectorAllocationObserver,
    pub marker: Ptr<MarkerBase>,
    pub current_allocated_size: usize,
}

rt::derives!(IncrementalMarkingAllocationObserver, base: StatsCollectorAllocationObserver);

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
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Dijkstra as i32 || number > Self::Steele as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl MarkerBase {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MarkerBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn to(&self) -> Ptr<UnifiedHeapMarker> { self.p().cast() }

    /// Returns the size of the bytes marked in the last invocation of
    /// `advance_marking_with_limits()`.
    #[inline]
    pub unsafe fn last_bytes_marked(&self) -> usize { self.last_bytes_marked }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<HeapBase> { self.heap }

    #[inline]
    pub unsafe fn visitor(&self) -> Ptr<Visitor> { self.visitor_2() }

    #[inline]
    pub unsafe fn is_marking(&self) -> bool { self.is_marking }

    #[inline]
    pub unsafe fn mutator_marking_state_for_testing(&self) -> Ptr<MutatorMarkingState> {
        self.mutator_marking_state.p()
    }
}

pub static INCREMENTAL_MARKING_ALLOCATION_OBSERVER_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingAllocationObserverVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IncrementalMarkingAllocationObserverVtable {
        allocated_object_size_increased: |p0, p1| unsafe { (*p0).allocated_object_size_increased(p1) },
        allocated_object_size_decreased: |p0, p1| unsafe {
            Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_object_size_decreased(p1)
        },
        reset_allocated_object_size: |p0, p1| unsafe {
            Ptr::new(p0 as *mut StatsCollectorAllocationObserver).reset_allocated_object_size(p1)
        },
        allocated_size_increased: |p0, p1| unsafe {
            Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_increased(p1)
        },
        allocated_size_decreased: |p0, p1| unsafe {
            Ptr::new(p0 as *mut StatsCollectorAllocationObserver).allocated_size_decreased(p1)
        },
    },
},));

impl MarkerBase {
    pub const MAXIMUM_INCREMENTAL_STEP_DURATION: TimeDelta = TimeDelta { delta: 2000 };

    #[inline(always)]
    pub unsafe fn visitor_2(&self) -> Ptr<Visitor> {
        Ptr::new(((*self.p().cast::<Ptr<MarkerBaseVtable>>()).visitor)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn conservative_visitor(&self) -> Ptr<ConservativeTracingVisitor> {
        Ptr::new(((*self.p().cast::<Ptr<MarkerBaseVtable>>()).conservative_visitor)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn stack_visitor(&self) -> Ptr<StackVisitor> {
        Ptr::new(((*self.p().cast::<Ptr<MarkerBaseVtable>>()).stack_visitor)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn concurrent_marker(&self) -> Ptr<ConcurrentMarkerBase> {
        Ptr::new(((*self.p().cast::<Ptr<MarkerBaseVtable>>()).concurrent_marker)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn schedule(&self) -> Ptr<IncrementalMarkingSchedule> {
        Ptr::new(((*self.p().cast::<Ptr<MarkerBaseVtable>>()).schedule)(self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_advance_marking_on_allocation_impl(&self) {
        ((*self.p().cast::<Ptr<MarkerBaseVtable>>()).advance_marking_on_allocation_impl)(self.p().raw())
    }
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
    type_info: ptr::null(),
    slots: MarkerBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visitor: |p0| rt::pure_virtual(),
        conservative_visitor: |p0| rt::pure_virtual(),
        stack_visitor: |p0| rt::pure_virtual(),
        concurrent_marker: |p0| rt::pure_virtual(),
        schedule: |p0| rt::pure_virtual(),
        schedule_incremental_marking_task: |p0| unsafe { (*p0).schedule_incremental_marking_task() },
        advance_marking_on_allocation_impl: |p0| unsafe { (*p0).advance_marking_on_allocation_impl() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Marker {
    pub base: MarkerBase,
    pub marking_visitor: MutatorMarkingVisitor,
    pub conservative_marking_visitor: ConservativeMarkingVisitor,
    pub schedule: unique_ptr<IncrementalMarkingSchedule, default_delete<IncrementalMarkingSchedule>>,
    pub concurrent_marker: ConcurrentMarker,
}

rt::derives!(Marker, base: MarkerBase);

impl Marker {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MarkerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.concurrent_marker.destroy();
        self.schedule.destroy_2();
        self.conservative_marking_visitor.destroy();
        self.marking_visitor.destroy();
        MarkerBase::destroy(self);
    }

    #[inline]
    pub unsafe fn visitor(&self) -> Ptr<Visitor> { self.marking_visitor.base.base.base.p() }

    #[inline]
    pub unsafe fn conservative_visitor(&self) -> Ptr<ConservativeTracingVisitor> {
        self.conservative_marking_visitor.base_conservative_tracing_visitor.p()
    }

    #[inline]
    pub unsafe fn stack_visitor(&self) -> Ptr<StackVisitor> { self.conservative_marking_visitor.base_stack_visitor.p() }

    #[inline]
    pub unsafe fn concurrent_marker(&self) -> Ptr<ConcurrentMarkerBase> { self.concurrent_marker.base.p() }

    #[inline]
    pub unsafe fn schedule(&self) -> Ptr<IncrementalMarkingSchedule> { self.schedule.get() }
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
    type_info: ptr::null(),
    slots: MarkerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visitor: |p0| unsafe {
            let p_ = (*p0).visitor();
            p_.raw()
        },
        conservative_visitor: |p0| unsafe {
            let p_ = (*p0).conservative_visitor();
            p_.raw()
        },
        stack_visitor: |p0| unsafe {
            let p_ = (*p0).stack_visitor();
            p_.raw()
        },
        concurrent_marker: |p0| unsafe {
            let p_ = (*p0).concurrent_marker();
            p_.raw()
        },
        schedule: |p0| unsafe {
            let p_ = (*p0).schedule();
            p_.raw()
        },
        schedule_incremental_marking_task: |p0| unsafe {
            Ptr::new(p0 as *mut MarkerBase).schedule_incremental_marking_task()
        },
        advance_marking_on_allocation_impl: |p0| unsafe {
            Ptr::new(p0 as *mut MarkerBase).advance_marking_on_allocation_impl()
        },
    },
},));

impl MarkerBase {
    #[inline]
    pub unsafe fn write_barrier_for_object<const TYPE: i32>(&self, header: Ptr<HeapObjectHeader>) {
        // The Dijkstra barrier bails out on marked objects.
        // The Steele barrier marks the object regardless of its current state.
        // It's important to make sure the object is marked here since unmarking
        // below for in construction objects expects a marked object.
        let was_already_marked = !header.try_mark_atomic();
        if TYPE == MarkerBaseWriteBarrierType::Dijkstra as i32 {
            if was_already_marked {
                return;
            }
        }
        // The barrier fired. Filter out in-construction objects here. This possibly
        // requires unmarking the object again.
        if header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            // In construction objects are traced only if they are unmarked. If marking
            // reaches this object again when it is fully constructed, it will re-mark
            // it and tracing it as a previously not fully constructed object would know
            // to bail out.
            header.unmark::<{ AccessMode::Atomic as u8 }>();
            self.mutator_marking_state.not_fully_constructed_worklist().push(header);
            return;
        }
        // DCHECK_IMPLIES(was_already_marked, type == MarkerBase::WriteBarrierType::Steele);
        if TYPE == MarkerBaseWriteBarrierType::Dijkstra as i32 || !was_already_marked {
            // Push previously unmarked objects to the write barrier worklist, even for
            // the Steele barrier, since popping from that worklist would also update
            // the marked bytes counter.
            self.mutator_marking_state.write_barrier_worklist().push(header);
        } else {
            // DCHECK((type == MarkerBase::WriteBarrierType::Steele) && was_already_marked);
            self.mutator_marking_state.retrace_marked_objects_worklist().push(header);
        }
    }
}

pub unsafe fn enter_incremental_marking_if_needed(config: MarkingConfig, heap: Ptr<HeapBase>) -> bool {
    // Independent of the marking type, we arm the incremental bits. This allows
    // for other systems to push objects onto marking worklists for later
    // processing.
    FlagUpdater::enter();
    heap.set_incremental_marking_in_progress(true);
    matches!(config.marking_type, HeapMarkingType::Incremental | HeapMarkingType::IncrementalAndConcurrent)
}

pub unsafe fn exit_incremental_marking_if_needed(config: MarkingConfig, heap: Ptr<HeapBase>) -> bool {
    FlagUpdater::exit();
    heap.set_incremental_marking_in_progress(false);
    matches!(config.marking_type, HeapMarkingType::Incremental | HeapMarkingType::IncrementalAndConcurrent)
}

pub unsafe fn drain_worklist_with_bytes_and_time_deadline<
    const SCOPE_ID: u32,
    const DEADLINE_CHECK_INTERVAL: usize,
    T: Copy,
    const N: u16,
    U: Copy,
>(
    stats_collector: Ptr<StatsCollector>,
    marking_state: Ptr<BasicMarkingState>,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: Ptr<WorklistLocal<T, N>>,
    callback: impl Fn(Ptr<U>) + Copy,
) -> bool
where
    Ptr<WorklistLocal<T, N>>: DrainWorklistWithPredicate<
            { ScopeContext::MutatorThread as u32 },
            StatsCollectorScopeId,
            U,
            DEADLINE_CHECK_INTERVAL,
        >,
{
    <Ptr<WorklistLocal<T, N>> as DrainWorklistWithPredicate<
        { ScopeContext::MutatorThread as u32 },
        StatsCollectorScopeId,
        U,
        DEADLINE_CHECK_INTERVAL,
    >>::drain_worklist_with_predicate(
        move || {
            marked_bytes_deadline <= marking_state.marked_bytes()
                || le_2(time_deadline.cmp(TimeTicks::now().base), CmpUnspecifiedParam { _empty: 0 })
        },
        move |ret: Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, { ScopeContext::MutatorThread as u32 }>>| {
            *ret.m() = InternalScope::new(stats_collector, StatsCollectorScopeId::from_raw(SCOPE_ID));
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn get_next_incremental_step_duration(
    schedule: Ptr<IncrementalMarkingSchedule>,
    heap: Ptr<HeapBase>,
) -> usize {
    schedule.get_next_incremental_step_duration(heap.stats_collector().allocated_object_size())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTask {
    pub base: Task,
    pub marker: Ptr<MarkerBase>,
    pub stack_state: EmbedderStackState,
    /// TODO(chromium:1056170): Change to CancelableTask.
    pub handle: SingleThreadedHandle,
}

rt::derives!(IncrementalMarkingTask, base: Task);

impl IncrementalMarkingTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IncrementalMarkingTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.handle.destroy();
        Task::destroy(self);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingTaskVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingTask),
    pub delete: unsafe fn(*mut IncrementalMarkingTask),
    pub run: unsafe fn(*mut IncrementalMarkingTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static INCREMENTAL_MARKING_TASK_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncrementalMarkingTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

impl IncrementalMarkingTask {
    pub unsafe fn construct(&self, marker: Ptr<MarkerBase>, stack_state: EmbedderStackState) {
        *self.p().cast::<Task>().m() = Task::new();
        self.m().vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_TASK_VTABLE));
        self.m().marker = marker;
        self.m().stack_state = stack_state;
        self.m().handle = SingleThreadedHandle::with_non_empty_tag(NonEmptyTag { _empty: 0 });
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn post(runner: Ptr<TaskRunner>, marker: Ptr<MarkerBase>) -> SingleThreadedHandle {
        // Incremental GC is possible only via the GCInvoker, so getting here
        // guarantees that either non-nestable tasks or conservative stack
        // scanning are supported. This is required so that the incremental
        // task can safely finalize GC if needed.
        // DCHECK_IMPLIES(marker->heap().stack_support() != HeapBase::StackSupport::SupportsConservativeStackScan,
        //     runner->non_nestable_tasks_enabled());
        let non_nestable_tasks_enabled = runner.dyn_non_nestable_tasks_enabled();
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, task = make_unique_incremental_marking_task(marker, if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }));
        let mut handle = SingleThreadedHandle::new_copy(task.handle);
        let _handle = rt::guard(handle.p());
        if non_nestable_tasks_enabled {
            runner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_192_VALUE.p() }),
            );
        } else {
            runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_774_VALUE.p() }),
            );
        }
        core::mem::forget(_handle);
        handle
    }

    pub unsafe fn run(&self) {
        if self.handle.is_canceled() {
            return;
        }
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.marker.heap().stats_collector(), StatsCollectorScopeId::IncrementalMark
        ));
        if self.marker.incremental_marking_step(self.stack_state) {
            // Incremental marking is done so should finalize GC.
            self.marker.heap().finalize_incremental_garbage_collection_if_needed(self.stack_state);
        }
    }
}

impl MarkerBase {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, platform: Ptr<Platform>, config: MarkingConfig) {
        self.m().vptr = Ptr::new(rt::table!(MARKER_BASE_VTABLE));
        self.m().heap = heap;
        self.m().config = config;
        self.m().platform = platform;
        self.m().foreground_task_runner = self.platform.get_foreground_task_runner();
        self.m().incremental_marking_handle = SingleThreadedHandle::new();
        self.incremental_marking_allocation_observer.construct(self.p());
        self.marking_worklists.construct();
        self.mutator_marking_state.construct(heap, self.marking_worklists.p(), heap.compactor().compaction_worklists());
        self.m().last_bytes_marked = 0;
        self.m().is_marking = false;
        self.m().main_marking_disabled_for_testing = false;
        self.m().visited_cross_thread_persistents_in_atomic_pause = false;
        self.m().processed_cross_thread_weakness = false;
        // DCHECK_IMPLIES(config.collection_type == CollectionType::Minor, heap.generational_gc_supported());
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MARKER_BASE_VTABLE));
        // The fixed point iteration may have found not-fully-constructed objects.
        // Such objects should have already been found through the stack scan though
        // and should thus already be marked.
        if !self.marking_worklists.not_fully_constructed_worklist().is_empty() {
            self.marking_worklists.not_fully_constructed_worklist().clear();
        }
        // |discovered_ephemeron_pairs_worklist| may still hold ephemeron pairs with
        // dead keys.
        if !self.marking_worklists.discovered_ephemeron_pairs_worklist().is_empty() {
            self.marking_worklists.discovered_ephemeron_pairs_worklist().clear();
        }
        self.marking_worklists.weak_containers_worklist().clear();
        self.mutator_marking_state.destroy();
        self.marking_worklists.destroy();
        self.incremental_marking_handle.destroy();
        self.foreground_task_runner.destroy();
    }
}

impl IncrementalMarkingAllocationObserver {
    pub unsafe fn construct(&self, marker: Ptr<MarkerBase>) {
        *self.p().cast::<StatsCollectorAllocationObserver>().m() = StatsCollectorAllocationObserver::new();
        self.m().vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_ALLOCATION_OBSERVER_VTABLE));
        self.m().marker = marker;
        self.m().current_allocated_size = 0;
    }

    pub unsafe fn allocated_object_size_increased(&self, delta: usize) {
        self.m().current_allocated_size = self.current_allocated_size.wrapping_add(delta);
        if self.current_allocated_size > Self::MIN_ALLOCATED_BYTES_PER_STEP {
            self.marker.advance_marking_on_allocation();
            self.m().current_allocated_size = 0;
        }
    }
}

impl MarkerBase {
    /// Initialize marking according to the given config. This method will
    /// trigger incremental/concurrent marking if needed.
    pub unsafe fn start_marking(&self) {
        rt::dcheck!(!self.is_marking);
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(),
            if matches!(self.config.marking_type, HeapMarkingType::Atomic) {
                StatsCollectorScopeId::AtomicMark
            } else {
                StatsCollectorScopeId::IncrementalMark
            },
        ));
        self.heap().stats_collector().notify_marking_started(
            self.config.collection_type,
            self.config.marking_type,
            self.config.is_forced_gc,
        );
        self.m().is_marking = true;
        if enter_incremental_marking_if_needed(self.config, self.heap()) {
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(),
                StatsCollectorScopeId::MarkIncrementalStart,
            ));
            // Performing incremental or concurrent marking.
            self.schedule().notify_incremental_marking_start();
            // Scanning the stack is expensive so we only do it at the atomic pause.
            self.visit_local_roots(EmbedderStackState::NoHeapPointers);
            self.dyn_schedule_incremental_marking_task();
            if matches!(self.config.marking_type, HeapMarkingType::IncrementalAndConcurrent) {
                self.mutator_marking_state.publish();
                self.concurrent_marker().start();
            }
            self.mark_strong_cross_thread_roots();
            self.heap().stats_collector().register_observer(self.incremental_marking_allocation_observer.p().cast());
        }
    }

    pub unsafe fn handle_not_fully_constructed_objects(&self) {
        if matches!(self.config.stack_state, EmbedderStackState::NoHeapPointers) {
            self.mutator_marking_state.flush_not_fully_constructed_objects();
        } else {
            self.mark_not_fully_constructed_objects();
        }
    }

    /// Signals entering the atomic marking pause. The method
    /// - stops incremental/concurrent marking;
    /// - flushes back any in-construction worklists if needed;
    /// - Updates the MarkingConfig if the stack state has changed;
    /// - marks local roots
    pub unsafe fn enter_atomic_pause(&self, stack_state: EmbedderStackState) {
        let _top_stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(), StatsCollectorScopeId::AtomicMark
        ));
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(), StatsCollectorScopeId::MarkAtomicPrologue
        ));
        let old_marking_type = self.config.marking_type;
        if exit_incremental_marking_if_needed(self.config, self.heap()) {
            // Cancel remaining incremental tasks. Concurrent marking jobs are left to
            // run in parallel with the atomic pause until the mutator thread runs out
            // of work.
            self.incremental_marking_handle.cancel_if_non_empty();
            self.heap().stats_collector().unregister_observer(self.incremental_marking_allocation_observer.p().cast());
        }
        self.m().config.stack_state = stack_state;
        self.m().config.marking_type = HeapMarkingType::Atomic;
        self.mutator_marking_state.set_in_atomic_pause();
        // visit_local_roots() also resets the LABs.
        self.visit_local_roots(self.config.stack_state);
        // Early marking of strong cross-thread roots before parallel marking. Helps
        // avoiding long single-threaded marking phases.
        self.mark_strong_cross_thread_roots();
        self.handle_not_fully_constructed_objects();
        if matches!(old_marking_type, HeapMarkingType::IncrementalAndConcurrent) {
            // Start parallel marking.
            self.mutator_marking_state.publish();
            let marker = self.concurrent_marker();
            if marker.is_active() {
                marker.notify_incremental_mutator_step_completed();
            } else {
                marker.start();
            }
        }
    }

    /// Re-enable concurrent marking assuming it isn't enabled yet in GC cycle.
    pub unsafe fn re_enable_concurrent_marking(&self) {
        check!(self.is_marking, c"is_marking_");
        if matches!(self.config.marking_type, HeapMarkingType::Atomic) {
            return;
        }
        let _cmp = matches!(self.config.marking_type, HeapMarkingType::Incremental);
        rt::check!(_cmp, v8_fatal, c"config_.marking_type == MarkingConfig::MarkingType::kIncremental");
        self.m().config.marking_type = HeapMarkingType::IncrementalAndConcurrent;
        self.mutator_marking_state.publish();
        let marker = self.concurrent_marker();
        check!(!marker.is_active(), c"!marker.IsActive()");
        marker.start();
        check!(marker.is_active(), c"marker.IsActive()");
    }

    /// Signals leaving the atomic marking pause. This method expects no more
    /// objects to be marked and merely updates marking states if needed.
    pub unsafe fn leave_atomic_pause(&self) {
        {
            let _top_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(), StatsCollectorScopeId::AtomicMark
            ));
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(), StatsCollectorScopeId::MarkAtomicEpilogue
            ));
            rt::dcheck!(!self.incremental_marking_handle.to_bool());
            let overall_marked_bytes = self
                .mutator_marking_state
                .marked_bytes()
                .wrapping_add(self.concurrent_marker().concurrently_marked_bytes());
            self.heap().stats_collector().notify_marking_completed(overall_marked_bytes);
            self.m().is_marking = false;
        }
        self.process_weakness();
        self.heap().set_stack_state_of_prev_gc(self.config.stack_state);
    }

    /// Enters the process-global pause. The phase marks cross-thread roots and
    /// acquires a lock that prevents any cross-thread references from being
    /// created.
    ///
    /// The phase is ended with `leave_atomic_pause()`.
    pub unsafe fn enter_process_global_atomic_pause(&self) { self.visit_cross_thread_roots(); }

    /// Combines:
    /// - enter_atomic_pause()
    /// - enter_process_global_atomic_pause()
    /// - advance_marking_with_limits()
    /// - process_weakness()
    /// - leave_atomic_pause()
    pub unsafe fn finish_marking(&self, stack_state: EmbedderStackState) {
        rt::dcheck!(self.is_marking);
        self.enter_atomic_pause(stack_state);
        self.enter_process_global_atomic_pause();
        {
            let _stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(), StatsCollectorScopeId::AtomicMark
            ));
            check!(
                self.advance_marking_with_limits(TimeDelta::max(), usize::MAX),
                c"AdvanceMarkingWithLimits(v8::base::TimeDelta::Max(), SIZE_MAX)"
            );
            if self.join_concurrent_marking_if_needed() {
                check!(
                    self.advance_marking_with_limits(TimeDelta::max(), usize::MAX),
                    c"AdvanceMarkingWithLimits(v8::base::TimeDelta::Max(), SIZE_MAX)"
                );
            }
            self.mutator_marking_state.publish();
        }
        self.leave_atomic_pause();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackJobTask {
    pub base: JobTask,
    pub marker: Ptr<MarkerBase>,
    pub callback_worklist: Ptr<Worklist<WeakCallbackItem, 64>>,
    pub broker: Ptr<LivenessBroker>,
}

rt::derives!(WeakCallbackJobTask, base: JobTask);

impl WeakCallbackJobTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WeakCallbackJobTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }

    #[inline]
    pub unsafe fn new(
        marker: Ptr<MarkerBase>,
        callback_worklist: Ptr<Worklist<WeakCallbackItem, 64>>,
        broker: Ptr<LivenessBroker>,
    ) -> Self {
        let mut this = Self { base: JobTask::new(), marker, callback_worklist, broker };
        this.vptr = Ptr::new(rt::table!(WEAK_CALLBACK_JOB_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let _stats_scope = rt::scoped(InternalScope::<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >::new(
            self.marker.heap().stats_collector(),
            ConcurrentScopeId::ConcurrentWeakCallback,
        ));
        rt::scoped!(WorklistLocal<WeakCallbackItem, 64>, local = WorklistLocal::new(self.callback_worklist));
        let mut item = rt::room!(WeakCallbackItem);
        while local.pop(item.p()) {
            rt::known(item.callback)(self.broker.raw(), item.parameter.raw());
        }
    }

    #[inline]
    pub unsafe fn get_max_concurrency(&self, worker_count: usize) -> usize {
        self.callback_worklist.size().wrapping_add(worker_count).min(1)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackJobTaskVtable {
    pub destroy: unsafe fn(*mut WeakCallbackJobTask),
    pub delete: unsafe fn(*mut WeakCallbackJobTask),
    pub run: unsafe fn(*mut WeakCallbackJobTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const WeakCallbackJobTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static WEAK_CALLBACK_JOB_TASK_VTABLE: rt::Const<(rt::VTable<WeakCallbackJobTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WeakCallbackJobTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

impl MarkerBase {
    pub unsafe fn process_cross_thread_weakness_if_needed(&self) {
        rt::dcheck!(matches!(self.config.marking_type, HeapMarkingType::Atomic));
        if self.processed_cross_thread_weakness {
            return;
        }
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.heap().stats_collector(), StatsCollectorScopeId::AtomicWeak));
        // Weakness callbacks are forbidden from allocating objects.
        rt::object!(disallow_gc_scope = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(self.mutator_marking_state.p()));
        // Processing cross-thread roots requires taking the global process lock.
        // Process these weak roots first to minimize the time the lock is held.
        ProcessGlobalLock::assert_held();
        check!(
            self.visited_cross_thread_persistents_in_atomic_pause,
            c"visited_cross_thread_persistents_in_atomic_pause_"
        );
        self.heap().get_weak_cross_thread_persistent_region().iterate(root_marking_visitor.base.base.p());
        ProcessGlobalLock::unlock();
        self.m().processed_cross_thread_weakness = true;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn process_weakness(&self) {
        rt::dcheck!(matches!(self.config.marking_type, HeapMarkingType::Atomic));
        self.process_cross_thread_weakness_if_needed();
        // Weakness callbacks are forbidden from allocating objects.
        rt::object!(disallow_gc_scope = DisallowGarbageCollectionScope::construct(self.heap.base_heap_handle.p()));
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.heap().stats_collector(), StatsCollectorScopeId::AtomicWeak));
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(self.mutator_marking_state.p()));
        // Launch the parallel job before anything else to provide the maximum time
        // slice for processing.
        let mut broker = LivenessBrokerFactory::create();
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = unique_ptr::<JobHandle, default_delete<JobHandle>>::from_ptrrtcvoid(Ptr::null()));
        if matches!(self.heap().marking_support(), HeapMarkingType::IncrementalAndConcurrent) {
            job_handle.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    self.platform.dyn_post_job(
                        TaskPriority::UserBlocking,
                        unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                            &mut rt::scoped(make_unique::<
                                _,
                                unique_ptr<WeakCallbackJobTask, default_delete<WeakCallbackJobTask>>,
                            >(WeakCallbackJobTask::new(
                                self.p(),
                                self.marking_worklists.parallel_weak_callback_worklist(),
                                broker.p(),
                            )))
                            .0,
                        )),
                    ),
                )
                .0,
            ));
        }
        // Process same-thread roots.
        self.heap().get_weak_persistent_region().iterate(root_marking_visitor.base.base.p());
        // Call weak callbacks on objects that may now be pointing to dead objects.

        if self.heap().generational_gc_supported() {
            let remembered_set = self.heap().remembered_set();
            if matches!(self.config.collection_type, CollectionType::Minor) {
                // Custom callbacks assume that untraced pointers point to not yet freed
                // objects. They must make sure that upon callback completion no
                // UntracedMember points to a freed object. This may not hold true if a
                // custom callback for an old object operates with a reference to a young
                // object that was freed on a minor collection cycle. To maintain the
                // invariant that UntracedMembers always point to valid objects, execute
                // custom callbacks for old objects on each minor collection cycle.
                remembered_set.execute_custom_callbacks(broker);
            } else {
                // For major GCs, just release all the remembered weak callbacks.
                remembered_set.release_custom_callbacks();
            }
        }
        {
            // First, process weak container callbacks.
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(),
                StatsCollectorScopeId::WeakContainerCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let collections_local = self.mutator_marking_state.weak_container_callback_worklist();
            while collections_local.pop(item.p()) {
                rt::known(item.callback)(broker.p().raw(), item.parameter.raw());
            }
        }
        {
            // Then, process custom weak callbacks.
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(),
                StatsCollectorScopeId::CustomCallbacksProcessing,
            ));
            let mut item = rt::room!(WeakCallbackItem);
            let custom_callbacks = self.mutator_marking_state.weak_custom_callback_worklist();
            while custom_callbacks.pop(item.p()) {
                rt::known(item.callback)(broker.p().raw(), item.parameter.raw());
                if self.heap().generational_gc_supported() {
                    self.heap().remembered_set().add_weak_callback(item);
                }
            }
        }
        if job_handle.to_bool() {
            job_handle.join();
        } else {
            let mut item = rt::room!(WeakCallbackItem);
            let local = self.mutator_marking_state.parallel_weak_callback_worklist();
            while local.pop(item.p()) {
                rt::known(item.callback)(broker.p().raw(), item.parameter.raw());
            }
        }
        // Weak callbacks should not add any new objects for marking.
        // DCHECK(marking_worklists.marking_worklist()->is_empty());
    }

    pub unsafe fn visit_local_roots(&self, stack_state: EmbedderStackState) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(), StatsCollectorScopeId::MarkVisitRoots
        ));
        // Reset LABs before scanning roots. LABs are cleared to allow
        // ObjectStartBitmap handling without considering LABs.
        self.heap().object_allocator().reset_linear_allocation_buffers();
        {
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(),
                StatsCollectorScopeId::MarkVisitPersistents,
            ));
            rt::local!(root_marking_visitor = RootMarkingVisitor::construct(self.mutator_marking_state.p()));
            self.heap().get_strong_persistent_region().iterate(root_marking_visitor.base.base.p());
        }
        if !matches!(stack_state, EmbedderStackState::NoHeapPointers) {
            let _stack_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(), StatsCollectorScopeId::MarkVisitStack
            ));
            self.heap().dyn_stack().set_marker_if_needed_and_callback(rt::function_ref!(move || {
                self.heap().dyn_stack().iterate_pointers_until_marker(self.stack_visitor());
            }));
        }
        if matches!(self.config.collection_type, CollectionType::Minor) {
            let _inner_stats_scope = rt::scoped(<InternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(
                self.heap().stats_collector(),
                StatsCollectorScopeId::MarkVisitRememberedSets,
            ));
            self.heap().remembered_set().visit(
                self.visitor_2(),
                self.conservative_visitor(),
                self.mutator_marking_state.p(),
            );
        }
    }

    pub unsafe fn visit_cross_thread_roots(&self) {
        let _inner_stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(),
            StatsCollectorScopeId::MarkVisitCrossThreadPersistents,
        ));
        let _cmp = matches!(self.config.marking_type, HeapMarkingType::Atomic);
        rt::check!(_cmp, v8_fatal, c"config_.marking_type == MarkingConfig::MarkingType::kAtomic");
        check!(
            !self.visited_cross_thread_persistents_in_atomic_pause,
            c"!visited_cross_thread_persistents_in_atomic_pause_"
        );
        // Lock guards against changes to {Weak}CrossThreadPersistent handles, that
        // may conflict with marking. E.g., a WeakCrossThreadPersistent may be
        // converted into a CrossThreadPersistent which requires that the handle
        // is either cleared or the object is retained.
        ProcessGlobalLock::lock();
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(self.mutator_marking_state.p()));
        self.heap().get_strong_cross_thread_persistent_region().iterate(root_marking_visitor.base.base.p());
        self.m().visited_cross_thread_persistents_in_atomic_pause = true;
    }

    pub unsafe fn mark_strong_cross_thread_roots(&self) {
        ProcessGlobalLock::lock();
        rt::local!(root_marking_visitor = RootMarkingVisitor::construct(self.mutator_marking_state.p()));
        self.heap().get_strong_cross_thread_persistent_region().iterate(root_marking_visitor.base.base.p());
        ProcessGlobalLock::unlock();
    }

    #[inline(always)]
    pub unsafe fn dyn_schedule_incremental_marking_task(&self) {
        ((*self.p().cast::<Ptr<MarkerBaseVtable>>()).schedule_incremental_marking_task)(self.p().raw())
    }

    pub unsafe fn schedule_incremental_marking_task(&self) {
        rt::dcheck!(!self.platform.is_null());
        if !self.foreground_task_runner.to_bool() || self.incremental_marking_handle.to_bool() {
            return;
        }
        self.incremental_marking_handle.assign_move(Ptr::to(
            &mut rt::scoped(IncrementalMarkingTask::post(self.foreground_task_runner.get(), self.p())).0,
        ));
    }

    pub unsafe fn incremental_marking_step_for_testing(&self, stack_state: EmbedderStackState) -> bool {
        self.incremental_marking_step(stack_state)
    }

    pub unsafe fn incremental_marking_step(&self, stack_state: EmbedderStackState) -> bool {
        if matches!(stack_state, EmbedderStackState::NoHeapPointers) {
            self.mutator_marking_state.flush_not_fully_constructed_objects();
        }
        self.m().config.stack_state = stack_state;
        let marked_bytes_limit = get_next_incremental_step_duration(self.schedule(), self.heap);
        self.advance_marking_with_limits(Self::MAXIMUM_INCREMENTAL_STEP_DURATION, marked_bytes_limit)
    }

    pub unsafe fn advance_marking_on_allocation(&self) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(), StatsCollectorScopeId::IncrementalMark
        ));
        let _nested_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(), StatsCollectorScopeId::MarkOnAllocation
        ));
        self.dyn_advance_marking_on_allocation_impl();
    }

    pub unsafe fn advance_marking_on_allocation_impl(&self) {
        let marked_bytes_limit = get_next_incremental_step_duration(self.schedule(), self.heap);
        if self.advance_marking_with_limits(Self::MAXIMUM_INCREMENTAL_STEP_DURATION, marked_bytes_limit) {
            // Schedule another incremental task for finalizing without a stack.
            self.dyn_schedule_incremental_marking_task();
        }
    }

    pub unsafe fn join_concurrent_marking_if_needed(&self) -> bool {
        if !matches!(self.config.marking_type, HeapMarkingType::Atomic) || !self.concurrent_marker().join() {
            return false;
        }
        // Concurrent markers may have pushed some "leftover" in-construction objects
        // after flushing in enter_atomic_pause.
        self.handle_not_fully_constructed_objects();
        rt::dcheck!(self.marking_worklists.not_fully_constructed_worklist().is_empty());
        true
    }

    pub unsafe fn notify_concurrent_marking_of_work_if_needed(&self, priority: TaskPriority) {
        let marker = self.concurrent_marker();
        if marker.is_active() {
            marker.notify_of_work_if_needed(priority);
        }
    }

    pub unsafe fn advance_marking_with_limits_epilogue(&self) {
        // Epilogue is only needed when marking is not finished.
        rt::dcheck!(!matches!(self.config.marking_type, HeapMarkingType::Atomic));
        self.dyn_schedule_incremental_marking_task();
        if matches!(self.config.marking_type, HeapMarkingType::IncrementalAndConcurrent) {
            self.concurrent_marker().notify_incremental_mutator_step_completed();
        }
    }

    /// Makes marking progress. The deadlines are only checked every few objects.
    /// - `max_duration`: A maximum marking duration.
    /// - `marked_bytes_limit`: Only process this many bytes. Ignored for
    ///   processing concurrent bailout objects.
    pub unsafe fn advance_marking_with_limits(&self, max_duration: TimeDelta, marked_bytes_limit: usize) -> bool {
        if self.main_marking_disabled_for_testing {
            self.advance_marking_with_limits_epilogue();
            return false;
        }
        let _deadline_scope = rt::scoped(InternalScope::new_str(
            self.heap().stats_collector(),
            StatsCollectorScopeId::MarkTransitiveClosureWithDeadline,
            c"max_duration_ms".p(),
            max_duration.in_milliseconds_f(),
            c"max_bytes".p(),
            marked_bytes_limit,
        ));
        self.m().last_bytes_marked = 0;
        let time_deadline = TimeTicks::now().add(max_duration);
        // `process_worklists_with_deadline()` below checks against `marked_bytes()`
        // which are never reset.
        let mut marked_bytes_deadline = marked_bytes_limit.wrapping_add(self.mutator_marking_state.marked_bytes());
        if marked_bytes_deadline < marked_bytes_limit {
            marked_bytes_deadline = usize::MAX;
        }
        let is_done = self.process_worklists_with_deadline(time_deadline, marked_bytes_deadline);
        self.m().last_bytes_marked = self.mutator_marking_state.recently_marked_bytes();
        self.schedule().add_mutator_thread_marked_bytes(self.last_bytes_marked);
        self.mutator_marking_state.publish();
        if !is_done {
            self.advance_marking_with_limits_epilogue();
        }
        is_done
    }

    /// Processes the worklists with given deadlines. The deadlines are only
    /// checked every few objects.
    /// - `time_deadline`: Time deadline that is always respected.
    /// - `marked_bytes_deadline`: Only process this many bytes. Ignored for
    ///   processing concurrent bailout objects.
    pub unsafe fn process_worklists_with_deadline(
        &self,
        time_deadline: TimeTicks,
        marked_bytes_deadline: usize,
    ) -> bool {
        let stats_collector = self.heap().stats_collector();
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(stats_collector, StatsCollectorScopeId::MarkTransitiveClosure));
        let mut saved_did_discover_new_ephemeron_pairs = false;
        loop {
            self.mutator_marking_state.reset_did_discover_new_ephemeron_pairs();
            if matches!(self.config.marking_type, HeapMarkingType::Atomic)
                || self.schedule().should_flush_ephemeron_pairs()
            {
                self.mutator_marking_state.flush_discovered_ephemeron_pairs();
            }
            // Bailout objects may be complicated to trace and thus might take longer
            // than other objects. Therefore we reduce the interval between deadline
            // checks to guarantee the deadline is not exceeded. This block also ignores
            // `marked_bytes_deadline` and instead forces marking of bailout objects
            // independent of the actual schedule. We only respect time deadlines here.
            if !drain_worklist_with_bytes_and_time_deadline::<
                { StatsCollectorScopeId::MarkProcessBailOutObjects as u32 },
                _,
                _,
                _,
                _,
            >(
                stats_collector,
                self.mutator_marking_state.base.p(),
                MARKED_BYTES_DEADLINE_FOR_BAILOUT_OBJECTS,
                time_deadline,
                self.mutator_marking_state.concurrent_marking_bailout_worklist(),
                move |item: Ptr<ConcurrentMarkingBailoutItem>| {
                    self.mutator_marking_state.account_marked_bytes_base_page(
                        BasePage::from_payload_mut(item.parameter),
                        item.bailedout_size,
                    );
                    rt::known(item.callback)(self.visitor_2().raw(), item.parameter.raw());
                },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline::<
                { StatsCollectorScopeId::MarkProcessNotFullyconstructedWorklist as u32 },
                150,
                _,
                _,
                _,
            >(
                stats_collector,
                self.mutator_marking_state.base.p(),
                marked_bytes_deadline,
                time_deadline,
                self.mutator_marking_state.previously_not_fully_constructed_worklist(),
                move |header: Ptr<HeapObjectHeader>| {
                    self.mutator_marking_state.account_marked_bytes(header);
                    dynamically_trace_marked_object::<{ AccessMode::NonAtomic as u8 }>(self.visitor_2(), header);
                },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline::<
                { StatsCollectorScopeId::MarkProcessMarkingWorklist as u32 },
                150,
                _,
                _,
                _,
            >(
                stats_collector,
                self.mutator_marking_state.base.p(),
                marked_bytes_deadline,
                time_deadline,
                self.mutator_marking_state.marking_worklist(),
                move |item: Ptr<TraceDescriptor>| {
                    let header = HeapObjectHeader::from_object(item.base_object_payload);
                    // DCHECK(!header.is_in_construction<AccessMode::NonAtomic>());
                    // DCHECK(header.is_marked<AccessMode::Atomic>());
                    self.mutator_marking_state.account_marked_bytes(header);
                    rt::known(item.callback)(self.visitor_2().raw(), item.base_object_payload.raw());
                },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline::<
                { StatsCollectorScopeId::MarkProcessWriteBarrierWorklist as u32 },
                150,
                _,
                _,
                _,
            >(
                stats_collector,
                self.mutator_marking_state.base.p(),
                marked_bytes_deadline,
                time_deadline,
                self.mutator_marking_state.write_barrier_worklist(),
                move |header: Ptr<HeapObjectHeader>| {
                    self.mutator_marking_state.account_marked_bytes(header);
                    dynamically_trace_marked_object::<{ AccessMode::NonAtomic as u8 }>(self.visitor_2(), header);
                },
            ) {
                return false;
            }
            if !drain_worklist_with_bytes_and_time_deadline::<
                { StatsCollectorScopeId::MarkProcessRetraceWorklist as u32 },
                150,
                _,
                _,
                _,
            >(
                stats_collector,
                self.mutator_marking_state.base.p(),
                marked_bytes_deadline,
                time_deadline,
                self.mutator_marking_state.retrace_marked_objects_worklist(),
                move |header: Ptr<HeapObjectHeader>| {
                    // Retracing does not increment marked bytes as the object has
                    // already been processed before.
                    dynamically_trace_marked_object::<{ AccessMode::NonAtomic as u8 }>(self.visitor_2(), header);
                },
            ) {
                return false;
            }
            saved_did_discover_new_ephemeron_pairs = self.mutator_marking_state.did_discover_new_ephemeron_pairs();
            if !drain_worklist_with_bytes_and_time_deadline::<
                { StatsCollectorScopeId::MarkProcessEphemerons as u32 },
                150,
                _,
                _,
                _,
            >(
                stats_collector,
                self.mutator_marking_state.base.p(),
                marked_bytes_deadline,
                time_deadline,
                self.mutator_marking_state.ephemeron_pairs_for_processing_worklist(),
                move |item: Ptr<EphemeronPairItem>| {
                    self.mutator_marking_state.process_ephemeron(
                        item.key,
                        item.value,
                        item.value_desc,
                        self.visitor_2(),
                    );
                },
            ) {
                return false;
            }
            if !(!self.mutator_marking_state.marking_worklist().is_local_and_global_empty()
                || saved_did_discover_new_ephemeron_pairs)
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

impl MarkerBase {
    pub unsafe fn mark_not_fully_constructed_objects(&self) {
        // Parallel marking may still be running which is why atomic extraction is
        // required.
        rt::object!(FlatHashSetHeapObjectHeader, mut objects = self.mutator_marking_state.not_fully_constructed_worklist().extract());
        if objects.empty() {
            return;
        }
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap().stats_collector(),
            StatsCollectorScopeId::MarkVisitNotFullyConstructedObjects,
        ));
        let begin = objects.begin_mut::<Ptr<HeapObjectHeader>>();
        let end = objects.end_mut::<Ptr<HeapObjectHeader>>();
        while ne_2(begin.p(), end.p()) {
            let object = *begin.deref::<Ptr<HeapObjectHeader>>();
            rt::dcheck!(!object.is_null());
            // trace_conservatively_if_needed delegates to either in-construction or
            // fully constructed handling. Both handlers have their own marked bytes
            // accounting and markbit handling (bailout).
            self.conservative_visitor().trace_conservatively_if_needed_heap_object_header(object);
            begin.inc();
        }
    }

    pub unsafe fn clear_all_worklists_for_testing(&self) {
        self.marking_worklists.clear_for_testing();
        let compaction_worklists = self.heap.compactor().compaction_worklists();
        if !compaction_worklists.is_null() {
            compaction_worklists.clear_for_testing();
        }
    }

    pub unsafe fn set_main_thread_marking_disabled_for_testing(&self, value: bool) {
        self.m().main_marking_disabled_for_testing = value;
    }

    pub unsafe fn wait_for_concurrent_marking_for_testing(&self) { self.concurrent_marker().join(); }
}

impl PauseConcurrentMarkingScope {
    pub unsafe fn construct(&self, marker: Ptr<MarkerBase>) {
        self.m().marker = marker;
        self.m().resume_on_exit = self.marker.concurrent_marker().cancel();
    }

    pub unsafe fn destroy(&self) {
        if self.resume_on_exit {
            self.marker.concurrent_marker().start();
        }
    }
}

impl Marker {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, platform: Ptr<Platform>, config: MarkingConfig) {
        MarkerBase::construct(self, heap, platform, config);
        self.m().vptr = Ptr::new(rt::table!(MARKER_VTABLE));
        self.marking_visitor.construct(heap, self.mutator_marking_state.p());
        self.conservative_marking_visitor.construct(
            heap,
            self.mutator_marking_state.p(),
            self.marking_visitor.base.base.base.p(),
        );
        self.m().schedule = IncrementalMarkingSchedule::create(false);
        self.concurrent_marker.construct(self.heap, self.marking_worklists.p(), self.schedule.get(), self.platform);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/marker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
