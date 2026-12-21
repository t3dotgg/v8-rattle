// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking.cc, src/heap/incremental-marking.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::TaskPriority;
use crate::include::v8_unwinder::StateTag;
use crate::lib::algorithm::max;
use crate::lib::compare::{CmpUnspecifiedParam, le_2, lt_strong_ordering_2};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::unordered_map::{UnorderedMapIsize, eq};
use crate::lib::utility::pair;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_implies};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{
    AllocationSpace, GarbageCollectionReason, GarbageCollector, ThreadKind, to_string_garbage_collection_reason,
};
use crate::src::copies::lib::memory::make_unique_incremental_marking_job;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{Heap, HeapState, IterateRootsMode, PagedSpaceIterator, SkipRoot};
use crate::src::heap::incremental_marking_job::IncrementalMarkingJob;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::{
    MarkCompactCollector, MarkCompactCollectorCallOrigin, RootMarkingVisitor, StartCompactionMode,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::minor_mark_sweep::{MinorMarkSweepCollector, YoungGenerationRootMarkingVisitor};
use crate::src::heap::mutable_page::{MarkingMode, MutablePage};
use crate::src::heap::sweeper::PauseMajorSweepingScope;
use crate::src::heap::weak_object_worklists::WeakObjects;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};

/// Describes in which context IncrementalMarking::step() is used in. This
/// information is used when marking finishes and for marking progress
/// heuristics.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepOrigin {
    /// The caller of step() is not allowed to complete marking right away. A task
    /// is scheduled to complete the GC. When the task isn't
    /// run soon enough, the stack guard mechanism will be used.
    V8,
    /// The caller of step() will complete marking by running the GC right
    /// afterwards.
    Task,
}

#[inline]
pub unsafe fn to_string(step_origin: StepOrigin) -> Ptr<i8> {
    match step_origin {
        StepOrigin::V8 => c"V8".p(),
        StepOrigin::Task => c"task".p(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarking {
    pub heap: Ptr<Heap>,
    pub major_collector: Ptr<MarkCompactCollector>,
    pub minor_collector: Ptr<MinorMarkSweepCollector>,
    pub weak_objects: Ptr<WeakObjects>,
    pub current_local_marking_worklists: Ptr<MarkingWorklistsLocal>,
    pub marking_state: Ptr<MarkingState>,
    pub start_time: TimeTicks,
    pub main_thread_marked_bytes: usize,
    /// A sample of concurrent_marking()->total_marked_bytes() at the last
    /// incremental marking step.
    pub bytes_marked_concurrently: usize,
    pub marking_mode: MarkingMode,
    pub is_compacting: bool,
    pub black_allocation: bool,
    pub completion_task_scheduled: bool,
    pub completion_task_timeout: TimeTicks,
    pub major_collection_requested_via_stack_guard: bool,
    pub incremental_marking_job: unique_ptr<IncrementalMarkingJob, default_delete<IncrementalMarkingJob>>,
    pub new_generation_observer: IncrementalMarkingObserver,
    pub old_generation_observer: IncrementalMarkingObserver,
    pub background_live_bytes_mutex: Mutex,
    pub background_live_bytes: UnorderedMapIsize,
    pub schedule: shared_ptr<IncrementalMarkingSchedule>,
    pub current_trace_id: optional_2<usize>,
}

impl IncrementalMarking {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.schedule.destroy();
        self.background_live_bytes.destroy_2();
        self.background_live_bytes_mutex.destroy();
        self.old_generation_observer.destroy();
        self.new_generation_observer.destroy();
        self.incremental_marking_job.destroy::<(), (), (), ()>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingObserver {
    pub base: AllocationObserver,
    pub incremental_marking: Ptr<IncrementalMarking>,
}

rt::derives!(IncrementalMarkingObserver, base: AllocationObserver);

impl IncrementalMarkingObserver {
    #[inline]
    pub unsafe fn destroy(&self) { AllocationObserver::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingObserverVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingObserver),
    pub delete: unsafe fn(*mut IncrementalMarkingObserver),
    pub step: unsafe fn(*mut IncrementalMarkingObserver, i32, usize, usize),
    pub get_next_step_size: unsafe fn(*mut IncrementalMarkingObserver) -> isize,
}

impl IncrementalMarking {
    #[inline]
    pub unsafe fn marking_mode(&self) -> MarkingMode { self.marking_mode }

    #[inline]
    pub unsafe fn is_minor_marking(&self) -> bool { matches!(self.marking_mode, MarkingMode::MinorMarking) }

    #[inline]
    pub unsafe fn is_major_marking(&self) -> bool { matches!(self.marking_mode, MarkingMode::MajorMarking) }

    #[inline]
    pub unsafe fn is_stopped(&self) -> bool { !self.is_marking() }

    #[inline]
    pub unsafe fn is_marking(&self) -> bool { !matches!(self.marking_mode, MarkingMode::NoMarking) }

    #[inline]
    pub unsafe fn is_major_marking_complete(&self) -> bool { self.is_major_marking() && self.should_finalize() }

    #[inline]
    pub unsafe fn major_collection_requested(&self) -> bool { self.major_collection_requested_via_stack_guard }

    #[inline]
    pub unsafe fn is_compacting(&self) -> bool { self.is_major_marking() && self.is_compacting }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    #[inline]
    pub unsafe fn incremental_marking_job(&self) -> Ptr<IncrementalMarkingJob> { self.incremental_marking_job.get() }

    #[inline]
    pub unsafe fn black_allocation(&self) -> bool { self.black_allocation }
}

pub static INCREMENTAL_MARKING_OBSERVER_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncrementalMarkingObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            step: |p0, p1, p2, p3| unsafe { (*p0).step(p1, p2, p3) },
            get_next_step_size: |p0| unsafe { Ptr::new(p0 as *mut AllocationObserver).get_next_step_size() },
        },
    },));

impl IncrementalMarking {
    #[inline]
    pub unsafe fn marking_state(&self) -> Ptr<MarkingState> { self.marking_state }

    #[inline]
    pub unsafe fn local_marking_worklists(&self) -> Ptr<MarkingWorklistsLocal> { self.current_local_marking_worklists }
}

pub const MAJOR_GC_YOUNG_GENERATION_ALLOCATION_OBSERVER_STEP: usize = (64 * KB) as usize;

pub const MAJOR_GC_OLD_GENERATION_ALLOCATION_OBSERVER_STEP: usize = (256 * KB) as usize;

pub const MAX_STEP_SIZE_ON_TASK: TimeDelta = TimeDelta { delta: 1000 };

pub const MAX_STEP_SIZE_ON_ALLOCATION: TimeDelta = TimeDelta { delta: 5000 };

pub const V8_ACTIVATION_THRESHOLD: usize = (8 * MB) as usize;

pub const GLOBAL_ACTIVATION_THRESHOLD: usize = (8 * MB) as usize;

pub unsafe fn get_max_duration(step_origin: StepOrigin) -> TimeDelta {
    if V8_FLAGS.predictable.to_value() {
        return TimeDelta::max();
    }
    match step_origin {
        StepOrigin::Task => MAX_STEP_SIZE_ON_TASK,
        StepOrigin::V8 => MAX_STEP_SIZE_ON_ALLOCATION,
    }
}

impl IncrementalMarkingObserver {
    pub unsafe fn construct(&self, incremental_marking: Ptr<IncrementalMarking>, step_size: isize) {
        *self.p().cast::<AllocationObserver>().m() = AllocationObserver::new(step_size);
        self.m().vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_OBSERVER_VTABLE));
        self.m().incremental_marking = incremental_marking;
    }

    pub unsafe fn step(&self, p1: i32, p2: usize, p3: usize) {
        let heap = self.incremental_marking.heap();
        let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(heap.isolate()));
        self.incremental_marking.advance_on_allocation();
    }
}

impl IncrementalMarking {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, weak_objects: Ptr<WeakObjects>) {
        self.m().heap = heap;
        self.m().major_collector = heap.mark_compact_collector();
        self.m().minor_collector = heap.minor_mark_sweep_collector();
        self.m().weak_objects = weak_objects;
        self.m().current_local_marking_worklists = Ptr::null();
        self.m().marking_state = heap.marking_state();
        self.m().start_time = TimeTicks::new();
        self.m().main_thread_marked_bytes = 0;
        self.m().bytes_marked_concurrently = 0;
        self.m().marking_mode = MarkingMode::NoMarking;
        self.m().is_compacting = false;
        self.m().black_allocation = false;
        self.m().completion_task_scheduled = false;
        self.m().completion_task_timeout = TimeTicks::new();
        self.m().major_collection_requested_via_stack_guard = false;
        self.m().incremental_marking_job = if V8_FLAGS.incremental_marking_task.to_value() {
            make_unique_incremental_marking_job(heap)
        } else {
            unique_ptr::<IncrementalMarkingJob, default_delete<IncrementalMarkingJob>>::from_ptrrtcvoid(Ptr::null())
        };
        self.new_generation_observer.construct(self.p(), MAJOR_GC_YOUNG_GENERATION_ALLOCATION_OBSERVER_STEP as isize);
        self.old_generation_observer.construct(self.p(), MAJOR_GC_OLD_GENERATION_ALLOCATION_OBSERVER_STEP as isize);
        self.background_live_bytes_mutex.construct();
        self.m().background_live_bytes = UnorderedMapIsize::new();
        self.m().schedule = <shared_ptr<IncrementalMarkingSchedule>>::new();
        self.m().current_trace_id = optional_2::<usize>::new();
    }

    pub unsafe fn mark_black_background(&self, obj: TaggedHeapObject, object_size: i32) {
        check!(self.marking_state().try_mark(obj), c"marking_state()->TryMark(obj)");
        let _guard = rt::scoped(MutexGuard::new(self.background_live_bytes_mutex.p()));
        let mut t = rt::room!(Ptr<MutablePage>);
        let p = self.background_live_bytes.index_move_2({
            t = MutablePage::from_heap_object(self.isolate(), obj);
            t.p()
        });
        *p.m() = (*p).wrapping_add(object_size as isize);
    }

    /// Checks whether incremental marking is safe to be started and whether it
    /// should be started.
    pub unsafe fn can_and_should_be_started(&self) -> bool {
        self.can_be_started() && self.heap.should_use_incremental_marking()
    }

    /// Checks whether incremental marking is safe to be started.
    pub unsafe fn can_be_started(&self) -> bool {
        // Only start incremental marking in a safe state:
        //   1) when incremental marking is turned on
        //   2) when we are currently not in a GC, and
        //   3) when we are currently not serializing or deserializing the heap, and
        //   4) not a shared heap.
        V8_FLAGS.incremental_marking.to_value()
            && matches!(self.heap.gc_state(), HeapState::NOT_IN_GC)
            && self.heap.deserialization_complete()
            && !self.isolate().serializer_enabled()
    }

    pub unsafe fn is_below_activation_thresholds(&self) -> bool {
        self.heap.old_generation_consumed_bytes() <= V8_ACTIVATION_THRESHOLD
            && self.heap.global_consumed_bytes() <= GLOBAL_ACTIVATION_THRESHOLD
    }

    pub unsafe fn start(
        &self,
        garbage_collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        reason: Ptr<i8>,
    ) {
        check!(self.is_stopped(), c"IsStopped()");
        check_implies!(
            matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR),
            !self.heap.sweeping_in_progress(),
            c"garbage_collector == GarbageCollector::MARK_COMPACTOR implies !heap_->sweeping_in_progress()"
        );
        check_implies!(
            matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER),
            !self.heap.minor_sweeping_in_progress(),
            c"garbage_collector == GarbageCollector::MINOR_MARK_SWEEPER implies !heap_->minor_sweeping_in_progress()"
        );
        // Do not invoke can_and_should_be_started() here again because its return value
        // might change across multiple invocations (its internal state could be
        // updated concurrently from another thread between invocations).
        check!(self.can_be_started(), c"CanBeStarted()");
        // The "current isolate" must be set correctly so we can access pointer
        // tables.
        rt::dcheck!(self.isolate() == Isolate::try_get_current());
        if V8_FLAGS.trace_incremental_marking.to_value() {
            let old_generation_size_mb = self.heap().old_generation_size_of_objects() / MB as usize;
            let old_generation_waste_mb = self.heap().old_generation_wasted_bytes() / MB as usize;
            let old_generation_allocated_mb = old_generation_size_mb + old_generation_waste_mb;
            let old_generation_limit_mb = self.heap().limits().old_generation_allocation_limit() / MB as usize;
            let old_generation_slack_mb: usize = if old_generation_allocated_mb > old_generation_limit_mb {
                0
            } else {
                old_generation_limit_mb.wrapping_sub(old_generation_allocated_mb)
            };
            let global_size_mb = self.heap().global_size_of_objects() / MB as usize;
            let global_waste_mb = self.heap().global_wasted_bytes() / MB as usize;
            let global_allocated_mb = global_size_mb + global_waste_mb;
            let global_limit_mb = self.heap().limits().global_allocation_limit() / MB as usize;
            let global_slack_mb: usize = if global_allocated_mb > global_limit_mb {
                0
            } else {
                global_limit_mb.wrapping_sub(global_allocated_mb)
            };
            self.isolate().print_with_timestamp(c"[IncrementalMarking] Start (%s): (size/waste/limit/slack) v8: %zuMB / %zuMB / %zuMB / %zuMB global: %zuMB / %zuMB / %zuMB / %zuMB\n".p(), rt::va!(to_string_garbage_collection_reason(gc_reason), old_generation_size_mb, old_generation_waste_mb, old_generation_limit_mb, old_generation_slack_mb, global_size_mb, global_waste_mb, global_limit_mb, global_slack_mb));
        }
        let counters = self.isolate().counters();
        let is_major = matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR);
        if is_major {
            // Reasons are only reported for major GCs
            counters.incremental_marking_reason().add_sample(gc_reason as i32);
        }
        rt::object!(
            incremental_marking_scope = NestedTimedHistogramScope::construct(
                if is_major {
                    counters.gc_incremental_marking_start()
                } else {
                    counters.gc_minor_incremental_marking_start()
                },
                Ptr::null()
            )
        );
        let scope_id: ScopeId =
            if is_major { ScopeId::MC_INCREMENTAL_START } else { ScopeId::MINOR_MS_INCREMENTAL_START };
        // DCHECK(!current_trace_id.has_value());
        self.current_trace_id
            .emplace::<usize>(Ptr::to(&mut (self.p().raw() as usize ^ self.heap.tracer().current_epoch() as usize)));
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap().tracer(), scope_id, ThreadKind::Main));
        self.heap.tracer().notify_incremental_marking_start();
        self.m().start_time = TimeTicks::now();
        self.m().completion_task_scheduled = false;
        self.m().completion_task_timeout = TimeTicks::new();
        self.m().main_thread_marked_bytes = 0;
        self.m().bytes_marked_concurrently = 0;
        if is_major {
            self.start_marking_major();
        } else {
            self.start_marking_minor();
        }
    }

    pub unsafe fn mark_roots(&self) {
        if self.is_major_marking() {
            rt::object!(root_visitor = RootMarkingVisitor::construct(self.heap.mark_compact_collector()));
            self.heap.iterate_roots(
                root_visitor.cast(),
                EnumSet::<SkipRoot, i32> { bits: 692, _of: PhantomData },
                IterateRootsMode::MainIsolate,
            );
        } else {
            rt::dcheck!(self.is_minor_marking());
            rt::object!(
                root_visitor = YoungGenerationRootMarkingVisitor::construct(self.heap.minor_mark_sweep_collector())
            );
            self.heap.iterate_roots(
                root_visitor.cast(),
                EnumSet::<SkipRoot, i32> { bits: 703, _of: PhantomData },
                IterateRootsMode::MainIsolate,
            );
            self.isolate().global_handles().iterate_young_strong_and_dependent_roots(root_visitor.cast());
        }
    }

    pub unsafe fn mark_roots_for_testing(&self) { self.mark_roots(); }

    pub unsafe fn start_marking_major(&self) {
        if self.isolate().serializer_enabled() {
            // Black allocation currently starts when we start incremental marking,
            // but we cannot enable black allocation while deserializing. Hence, we
            // have to delay the start of incremental marking in that case.
            if V8_FLAGS.trace_incremental_marking.to_value() {
                self.isolate()
                    .print_with_timestamp(c"[IncrementalMarking] Start delayed - serializer\n".p(), rt::va!());
            }
            return;
        }
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(c"[IncrementalMarking] Start marking\n".p(), rt::va!());
        }
        self.heap.invoke_incremental_marking_prologue_callbacks();
        // Free all existing LABs in the heap such that selecting evacuation
        // candidates does not need to deal with LABs on a page. While we don't need
        // this for correctness, we want to avoid creating additional work for
        // evacuation.
        self.heap.free_linear_allocation_areas();
        self.heap.young_pending_allocations().reset_version();
        self.m().is_compacting = self.major_collector.start_compaction(StartCompactionMode::Incremental);
        // The schedule is acquired for CppHeap as well. Initialize it early.
        self.schedule.assign_unique_ptr::<default_delete<IncrementalMarkingSchedule>, _>(Ptr::to(
            &mut rt::scoped(IncrementalMarkingSchedule::create(V8_FLAGS.predictable.to_value())).0,
        ));
        self.schedule.notify_incremental_marking_start();
        if V8_FLAGS.incremental_marking_unified_schedule.to_value() {
            self.major_collector.start_marking(shared_ptr::new_copy(self.schedule));
        } else {
            self.major_collector.start_marking(shared_ptr::new());
        }
        self.m().current_local_marking_worklists = self.major_collector.local_marking_worklists();
        self.m().marking_mode = MarkingMode::MajorMarking;
        self.heap.set_is_marking_flag(true);
        MarkingBarrier::activate_all(self.heap(), self.is_compacting);
        self.isolate().traced_handles().set_is_marking(true);
        self.start_black_allocation();
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_ROOTS);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_ROOTS);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap().tracer(),
                ScopeId::MC_MARK_ROOTS,
                ThreadKind::Main,
            ));
            self.mark_roots();
        }
        if V8_FLAGS.concurrent_marking.to_value() && !self.heap.is_tearing_down() {
            self.heap
                .concurrent_marking()
                .try_schedule_job(GarbageCollector::MARK_COMPACTOR, TaskPriority::UserVisible);
        }
        // Ready to start incremental marking.
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(c"[IncrementalMarking] Running\n".p(), rt::va!());
        }
        {
            // `start_marking()` may call back into V8 in corner cases, requiring that
            // marking (including write barriers) is fully set up.
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_MARK_EMBEDDER_PROLOGUE);
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap().tracer(),
                ScopeId::MC_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            CppHeap::from(self.heap().cpp_heap()).start_marking();
        }
        self.heap.invoke_incremental_marking_epilogue_callbacks();
        self.heap
            .allocator()
            .add_allocation_observer(self.old_generation_observer.p().cast(), self.new_generation_observer.p().cast());
        if !self.incremental_marking_job().is_null() {
            self.incremental_marking_job().schedule_task();
        }
    }

    pub unsafe fn start_marking_minor(&self) {
        // Removed serializer_enabled() check because we don't do black allocation.

        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(c"[IncrementalMarking] (MinorMS) Start marking\n".p(), rt::va!());
        }
        self.heap.free_linear_allocation_areas();
        self.heap.young_pending_allocations().reset_version();
        // We only reach this code if Heap::should_use_background_threads() returned
        // true. So we can force the use of background threads here.
        self.minor_collector.start_marking(true);
        self.m().current_local_marking_worklists = self.minor_collector.local_marking_worklists();
        self.m().marking_mode = MarkingMode::MinorMarking;
        self.heap.set_is_minor_marking_flag(true);
        {
            rt::object!(pause_sweeping_scope = PauseMajorSweepingScope::construct(self.heap.sweeper()));
            MarkingBarrier::activate_young(self.heap());
        }
        {
            rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MINOR_MS_MARK_INCREMENTAL_SEED);
            rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MINOR_MS_MARK_INCREMENTAL_SEED);
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                self.heap().tracer(),
                ScopeId::MINOR_MS_MARK_INCREMENTAL_SEED,
                ThreadKind::Main,
            ));
            self.mark_roots();
        }
        if V8_FLAGS.concurrent_minor_ms_marking.to_value() && !self.heap.is_tearing_down() {
            self.local_marking_worklists().publish_work();
            self.heap
                .concurrent_marking()
                .try_schedule_job(GarbageCollector::MINOR_MARK_SWEEPER, TaskPriority::UserVisible);
        }
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(c"[IncrementalMarking] (MinorMS) Running\n".p(), rt::va!());
        }
        rt::dcheck!(!self.is_compacting);
        // Allocation observers are not currently used by MinorMS because we don't
        // do incremental marking.
    }

    pub unsafe fn start_black_allocation(&self) {
        rt::dcheck!(!self.black_allocation);
        rt::dcheck!(self.is_major_marking());
        self.m().black_allocation = true;
        if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
            self.heap().allocator().free_linear_allocation_areas_and_reset_free_lists();
        } else {
            self.heap().allocator().mark_linear_allocation_areas_black();
        }
        if self.isolate().is_shared_space_isolate() {
            self.isolate().global_safepoint().iterate_shared_space_and_client_isolates(|client: Ptr<Isolate>| {
                if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
                    client.heap_mut().free_shared_linear_allocation_areas_and_reset_free_lists();
                } else {
                    client.heap_mut().mark_shared_linear_allocation_areas_black();
                }
            });
        }
        self.heap().safepoint().iterate_local_heaps(|local_heap: Ptr<LocalHeap>| {
            if FlagValues::BLACK_ALLOCATED_PAGES.to_value() {
                // The freelists of the underlying spaces must anyway be empty after the
                // first call to free_linear_allocation_areas_and_reset_free_lists(). However,
                // don't call free_linear_allocation_areas(), since it also frees the
                // shared-space areas.
                local_heap.free_linear_allocation_areas_and_reset_free_lists();
            } else {
                local_heap.mark_linear_allocation_areas_black();
            }
        });
        self.start_pointer_table_black_allocation();
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(c"[IncrementalMarking] Black allocation started\n".p(), rt::va!());
        }
    }

    pub unsafe fn finish_black_allocation(&self) {
        if !self.black_allocation {
            return;
        }
        // Don't fixup the marking bitmaps of the black allocated pages, since the
        // concurrent marker may still be running and will access the page flags.
        self.m().black_allocation = false;
        self.stop_pointer_table_black_allocation();
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(c"[IncrementalMarking] Black allocation finished\n".p(), rt::va!());
        }
    }

    pub unsafe fn start_pointer_table_black_allocation(&self) {
        self.heap().old_external_pointer_space().set_allocate_black(true);
        self.heap().cpp_heap_pointer_space().set_allocate_black(true);
        self.heap().trusted_pointer_space().set_allocate_black(true);
        self.heap().js_dispatch_table_space().set_allocate_black(true);
        // Enable black allocation for shared spaces we own.
        if self.isolate().owns_shareable_data() {
            self.isolate().shared_external_pointer_space().set_allocate_black(true);
            self.isolate().shared_trusted_pointer_space().set_allocate_black(true);
        }
    }

    pub unsafe fn stop_pointer_table_black_allocation(&self) {
        self.heap().old_external_pointer_space().set_allocate_black(false);
        self.heap().cpp_heap_pointer_space().set_allocate_black(false);
        self.heap().trusted_pointer_space().set_allocate_black(false);
        self.heap().js_dispatch_table_space().set_allocate_black(false);
        // Disable black allocation for shared spaces we own.
        if self.isolate().owns_shareable_data() {
            self.isolate().shared_external_pointer_space().set_allocate_black(false);
            self.isolate().shared_trusted_pointer_space().set_allocate_black(false);
        }
    }

    /// Returns the actual used time and actually marked bytes.
    pub unsafe fn cpp_heap_step(
        &self,
        max_duration: TimeDelta,
        marked_bytes_limit: optional_2<usize>,
        step_origin: StepOrigin,
    ) -> pair<TimeDelta, usize> {
        rt::dcheck!(self.is_marking());
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        if !cpp_heap.incremental_marking_supported() {
            return pair::<TimeDelta, usize>::new_time_delta();
        }
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap().tracer(),
            ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING,
            ThreadKind::Main,
        ));
        let start = TimeTicks::now();
        cpp_heap.advance_marking(
            max_duration,
            marked_bytes_limit,
            if matches!(step_origin, StepOrigin::Task) {
                EmbedderStackState::NoHeapPointers
            } else {
                EmbedderStackState::MayContainHeapPointers
            },
        );
        pair::with_u1(TimeTicks::now().sub(start), cpp_heap.last_bytes_marked())
    }

    /// Returns true if incremental marking was running and false otherwise.
    pub unsafe fn stop(&self) -> bool {
        if self.is_stopped() {
            return false;
        }
        if V8_FLAGS.trace_incremental_marking.to_value() {
            let old_generation_size_mb = (self.heap().old_generation_size_of_objects() / MB as usize) as i32;
            let old_generation_waste_mb = (self.heap().old_generation_wasted_bytes() / MB as usize) as i32;
            let old_generation_limit_mb = (self.heap().limits().old_generation_allocation_limit() / MB as usize) as i32;
            self.isolate().print_with_timestamp(
                c"[IncrementalMarking] Stopping: old generation size %dMB, waste %dMB, limit %dMB, overshoot %dMB\n"
                    .p(),
                rt::va!(
                    old_generation_size_mb,
                    old_generation_waste_mb,
                    old_generation_limit_mb,
                    old_generation_size_mb
                        .wrapping_add(old_generation_waste_mb)
                        .wrapping_sub(old_generation_limit_mb)
                        .max(0)
                ),
            );
        }
        if self.is_major_marking() {
            self.heap().allocator().remove_allocation_observer(
                self.old_generation_observer.p().cast(),
                self.new_generation_observer.p().cast(),
            );
            self.m().major_collection_requested_via_stack_guard = false;
            self.isolate().stack_guard().clear_gc();
        }
        self.m().marking_mode = MarkingMode::NoMarking;
        self.m().current_local_marking_worklists = Ptr::null();
        self.current_trace_id.reset();
        self.heap.set_is_marking_flag(false);
        self.heap.set_is_minor_marking_flag(false);
        self.m().is_compacting = false;
        self.finish_black_allocation();
        // Merge live bytes counters of background threads
        let begin = self.background_live_bytes.begin_mut();
        let end = self.background_live_bytes.end_mut();
        while !eq(begin, end) {
            let pair = begin.deref();
            let memory_chunk = pair.first;
            let live_bytes = pair.second;
            if live_bytes != 0 {
                memory_chunk.increment_live_bytes_atomically(live_bytes);
            }
            begin.inc();
        }
        self.background_live_bytes.clear_2();
        self.schedule.reset();
        true
    }

    pub unsafe fn old_generation_size_of_objects(&self) -> usize {
        // TODO(v8:14140): This is different to Heap::old_generation_size_of_objects() in
        // that it only considers shared space for the shared space isolate. Consider
        // adjusting the Heap version.
        let is_shared_space_isolate = self.heap.isolate().is_shared_space_isolate();
        let mut total: usize = 0;
        let spaces = PagedSpaceIterator::new(self.heap);
        let mut space = spaces.next();
        while !space.is_null() {
            'next: {
                if matches!(space.identity(), AllocationSpace::SHARED_SPACE) && !is_shared_space_isolate {
                    break 'next;
                }
                total = total.wrapping_add(space.size_of_objects());
            }
            space = spaces.next();
        }
        total = total.wrapping_add(self.heap.lo_space().size_of_objects());
        total = total.wrapping_add(self.heap.code_lo_space().size_of_objects());
        if !self.heap.shared_lo_space().is_null() && is_shared_space_isolate {
            total = total.wrapping_add(self.heap.shared_lo_space().size_of_objects());
        }
        total
    }

    pub unsafe fn should_wait_for_task(&self) -> bool {
        if !self.completion_task_scheduled {
            if self.incremental_marking_job().is_null() {
                return false;
            }
            self.incremental_marking_job().schedule_task();
            self.m().completion_task_scheduled = true;
            if !self.try_initialize_task_timeout() {
                return false;
            }
        }
        let now = TimeTicks::now();
        let wait_for_task =
            lt_strong_ordering_2(now.cmp(self.completion_task_timeout.base), CmpUnspecifiedParam { _empty: 0 });
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(
                c"[IncrementalMarking] Completion: %s GC via stack guard, time left: %.1fms\n".p(),
                rt::va!(
                    if wait_for_task { c"Delaying".p() } else { c"Not delaying".p() },
                    self.completion_task_timeout.sub(now).in_milliseconds_f()
                ),
            );
        }
        self.heap.is_gc_tracing_category_enabled();
        wait_for_task
    }

    pub unsafe fn try_initialize_task_timeout(&self) -> bool {
        rt::dcheck!(!self.incremental_marking_job().is_null());
        // Allowed overshoot percentage of incremental marking walltime.
        let allowed_overshoot_percent_based_on_walltime: f64 = 0.1;
        // Minimum overshoot in ms. This is used to allow moving away from stack
        // when marking was fast.
        let min_allowed_overshoot = TimeDelta { delta: 50000 };
        let now = TimeTicks::now();
        let allowed_overshoot = *max(
            min_allowed_overshoot.p(),
            Ptr::to(&mut TimeDelta::from_milliseconds_d(
                now.sub(self.start_time).in_milliseconds_f() * allowed_overshoot_percent_based_on_walltime,
            )),
        );
        let optional_avg_time_to_marking_task = self.incremental_marking_job().average_time_to_task();
        // Only allowed to delay if the recorded average exists and is below the
        // threshold.
        let mut delaying = optional_avg_time_to_marking_task.base.has_value()
            && le_2(
                optional_avg_time_to_marking_task.value().cmp(allowed_overshoot),
                CmpUnspecifiedParam { _empty: 0 },
            );
        let optional_time_to_current_task = self.incremental_marking_job().current_time_to_task();
        // Don't bother delaying if the currently scheduled task is already waiting
        // too long.
        delaying = delaying
            && (!optional_time_to_current_task.base.has_value()
                || le_2(
                    optional_time_to_current_task.value().cmp(allowed_overshoot),
                    CmpUnspecifiedParam { _empty: 0 },
                ));
        if delaying {
            let delta: TimeDelta = if !optional_time_to_current_task.base.has_value() {
                allowed_overshoot
            } else {
                allowed_overshoot.sub(*optional_time_to_current_task.value())
            };
            self.m().completion_task_timeout = now.add(delta);
        }
        // DCHECK_IMPLIES(!delaying, completion_task_timeout <= now);
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.isolate().print_with_timestamp(c"[IncrementalMarking] Completion: %s GC via stack guard, avg time to task: %.1fms, current time to task: %.1fms allowed overshoot: %.1fms\n".p(), rt::va!(if delaying { c"Delaying".p() } else { c"Not delaying".p() }, if optional_avg_time_to_marking_task.base.has_value() { optional_avg_time_to_marking_task.in_milliseconds_f() } else { f32::NAN as f64 }, if optional_time_to_current_task.base.has_value() { optional_time_to_current_task.in_milliseconds_f() } else { f32::NAN as f64 }, allowed_overshoot.in_milliseconds_f()));
        }
        self.heap.is_gc_tracing_category_enabled();
        delaying
    }

    pub unsafe fn get_scheduled_bytes(&self, step_origin: StepOrigin) -> usize {
        self.fetch_bytes_marked_concurrently();
        // TODO(v8:14140): Consider the size including young generation here as well
        // as the full marker marks both the young and old generations.
        let mut estimated_live_bytes = self.old_generation_size_of_objects();
        if V8_FLAGS.incremental_marking_unified_schedule.to_value() {
            estimated_live_bytes = estimated_live_bytes.wrapping_add(CppHeap::from(self.heap.cpp_heap()).used_size());
        }
        let marked_bytes_limit = self.schedule.get_next_incremental_step_duration(estimated_live_bytes);
        if V8_FLAGS.trace_incremental_marking.to_value() {
            let step_info = self.schedule.get_current_step_info();
            self.isolate().print_with_timestamp(c"[IncrementalMarking] Schedule: %zuKB to mark, origin: %s, elapsed: %.1f, marked: %zuKB (mutator: %zuKB, concurrent %zuKB), expected marked: %zuKB, estimated live: %zuKB, schedule delta: %+liKB\n".p(), rt::va!(marked_bytes_limit / KB as usize, to_string(step_origin), step_info.elapsed_time.in_milliseconds_f(), step_info.marked_bytes() / KB as usize, step_info.mutator_marked_bytes / KB as usize, step_info.concurrent_marked_bytes / KB as usize, step_info.expected_marked_bytes / KB as usize, step_info.estimated_live_bytes / KB as usize, step_info.scheduled_delta_bytes() / KB as isize));
        }
        marked_bytes_limit
    }

    /// Performs incremental marking step and finalizes marking if complete.
    pub unsafe fn advance_and_finalize_if_complete(&self) {
        let max_bytes_to_process = self.get_scheduled_bytes(StepOrigin::Task);
        self.step(get_max_duration(StepOrigin::Task), max_bytes_to_process, StepOrigin::Task);
        if self.is_major_marking_complete() {
            self.heap().finalize_incremental_marking_atomically(GarbageCollectionReason::FinalizeMarkingViaTask);
        }
    }

    /// Performs incremental marking step and finalizes marking if the stack guard
    /// was already armed. If marking is complete but the stack guard wasn't armed
    /// yet, a finalization task is scheduled.
    pub unsafe fn advance_and_finalize_if_necessary(&self) {
        if !self.is_major_marking() {
            return;
        }
        rt::dcheck!(!self.heap.always_allocate());
        self.advance_on_allocation();
        if self.major_collection_requested_via_stack_guard && self.is_major_marking_complete() {
            self.heap().finalize_incremental_marking_atomically(GarbageCollectionReason::FinalizeMarkingViaStackGuard);
        }
    }

    /// Performs incremental marking step for unit tests.
    pub unsafe fn advance_for_testing(&self, max_duration: TimeDelta, max_bytes_to_mark: usize) {
        self.step(max_duration, max_bytes_to_mark, StepOrigin::V8);
    }

    /// Performs incremental marking step and schedules job for finalization if
    /// marking completes.
    pub unsafe fn advance_on_allocation(&self) {
        rt::dcheck!(matches!(self.heap.gc_state(), HeapState::NOT_IN_GC));
        // DCHECK(v8_flags.incremental_marking);
        rt::dcheck!(self.is_major_marking());
        let max_bytes_to_process = self.get_scheduled_bytes(StepOrigin::V8);
        self.step(get_max_duration(StepOrigin::V8), max_bytes_to_process, StepOrigin::V8);
        // Bail out when an AlwaysAllocateScope is active as the assumption is that
        // there's no GC being triggered. Check this condition at last position to
        // allow a completion task to be scheduled.
        if self.is_major_marking_complete() && !self.should_wait_for_task() && !self.heap().always_allocate() {
            // When completion task isn't run soon enough, fall back to stack guard to
            // force completion.
            self.m().major_collection_requested_via_stack_guard = true;
            self.isolate().stack_guard().request_gc();
        }
    }

    pub unsafe fn should_finalize(&self) -> bool {
        rt::dcheck!(self.is_marking());
        let cpp_heap = CppHeap::from(self.heap.cpp_heap());
        self.heap().mark_compact_collector().local_marking_worklists().is_empty()
            && cpp_heap.should_finalize_incremental_marking()
    }

    /// Fetches marked byte counters from the concurrent marker.
    pub unsafe fn fetch_bytes_marked_concurrently(&self) {
        if !V8_FLAGS.concurrent_marking.to_value() {
            return;
        }
        let current_bytes_marked_concurrently = self.heap().concurrent_marking().total_marked_bytes();
        // The concurrent_marking()->total_marked_bytes() is not monotonic for a
        // short period of time when a concurrent marking task is finishing.
        if current_bytes_marked_concurrently > self.bytes_marked_concurrently {
            let delta = current_bytes_marked_concurrently.wrapping_sub(self.bytes_marked_concurrently);
            self.schedule.add_concurrently_marked_bytes(delta);
            self.m().bytes_marked_concurrently = current_bytes_marked_concurrently;
        }
    }

    pub unsafe fn step(&self, max_duration: TimeDelta, mut marked_bytes_limit: usize, step_origin: StepOrigin) {
        rt::object!(
            incremental_marking_scope =
                NestedTimedHistogramScope::construct(self.isolate().counters().gc_incremental_marking(), Ptr::null())
        );
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(self.heap.tracer(), ScopeId::MC_INCREMENTAL, ThreadKind::Main));
        rt::dcheck!(self.is_major_marking());
        let start = TimeTicks::now();
        if V8_FLAGS.concurrent_marking.to_value() {
            // It is safe to merge back all objects that were on hold to the shared
            // work list at Step because we are at a safepoint where all objects
            // are properly initialized. The exception is the last allocated object
            // before invoking an AllocationObserver. This allocation had no way to
            // escape and get marked though.
            self.local_marking_worklists().merge_on_hold();
            self.heap()
                .mark_compact_collector()
                .maybe_enable_background_threads_in_cycle(MarkCompactCollectorCallOrigin::IncrementalMarkingStep);
        }
        if matches!(step_origin, StepOrigin::Task) {
            // We cannot publish the pending allocations for V8 step origin because the
            // last object was allocated before invoking the step.
            self.heap().publish_main_thread_pending_allocations();
        }
        // Perform a single V8 and a single embedder step. In case both have been
        // observed as empty back to back, we can finalize.
        //
        // This ignores that case where the embedder finds new V8-side objects. The
        // assumption is that large graphs are well connected and can mostly be
        // processed on their own. For small graphs, helping is not necessary.
        //
        // The idea of a unified incremental marking step is the following:
        // - We use a single schedule for both V8 and CppHeap.
        // - Process CppHeap first in here as there's some objects in there that can
        //   only be processed on the main thread.
        // - Use the left over time and bytes for a V8 step.
        // - We ignore the case where both individual steps discover new references to
        //   each other and assume that graphs are generally well connected.
        // - Always flush objects to enable concurrent marking to make progress.

        // Start with a CppHeap step as there's objects on CppHeap that must be marked
        // on the main thread.
        let cpp_heap_marked_bytes_limit = optional_2::<usize>::new();
        if V8_FLAGS.incremental_marking_unified_schedule.to_value() {
            cpp_heap_marked_bytes_limit.emplace::<Ptr<usize>>(marked_bytes_limit.p());
        }
        let pair { first: cpp_heap_duration, second: cpp_heap_marked_bytes } =
            self.cpp_heap_step(max_duration, cpp_heap_marked_bytes_limit, step_origin);
        // Add an optional V8 step if we are not exceeding our limits.
        let mut v8_marked_bytes: usize = 0;
        let mut v8_time = TimeDelta::new();
        if lt_strong_ordering_2(cpp_heap_duration.cmp(max_duration), CmpUnspecifiedParam { _empty: 0 })
            && (!V8_FLAGS.incremental_marking_unified_schedule.to_value() || cpp_heap_marked_bytes < marked_bytes_limit)
        {
            let v8_start = TimeTicks::now();
            let v8_marked_bytes_limit: usize = if V8_FLAGS.incremental_marking_unified_schedule.to_value() {
                marked_bytes_limit.wrapping_sub(cpp_heap_marked_bytes)
            } else {
                marked_bytes_limit
            };
            v8_marked_bytes = self
                .major_collector
                .process_marking_worklist_default(max_duration.sub(cpp_heap_duration), v8_marked_bytes_limit)
                .first;
            v8_time = TimeTicks::now().sub(v8_start);
            self.heap.tracer().add_incremental_marking_step(v8_time.in_milliseconds_f(), v8_marked_bytes);
        }
        if V8_FLAGS.concurrent_marking.to_value() {
            self.local_marking_worklists().share_work();
            self.heap
                .concurrent_marking()
                .reschedule_job_if_needed(GarbageCollector::MARK_COMPACTOR, TaskPriority::UserVisible);
        }
        if V8_FLAGS.trace_incremental_marking.to_value() || self.heap.is_gc_extra_tracing_category_enabled() {
            let v8_max_duration = max_duration.sub(cpp_heap_duration);
            let v8_marked_bytes_limit: usize = if marked_bytes_limit > cpp_heap_marked_bytes {
                marked_bytes_limit.wrapping_sub(cpp_heap_marked_bytes)
            } else {
                0
            };
            let overall_duration = TimeTicks::now().sub(start);
            let marking_speed_in_bytes_per_ms =
                self.heap().tracer().incremental_marking_speed_in_bytes_per_millisecond();
            if V8_FLAGS.trace_incremental_marking.to_value() {
                self.isolate().print_with_timestamp(c"[IncrementalMarking] Step: origin: %s overall: %.1fms V8: %zuKB (%zuKB), %.1fms (%.1fms), %.1fMB/s CppHeap: %zuKB (%zuKB), %.1fms (%.1fms)\n".p(), rt::va!(to_string(step_origin), overall_duration.in_milliseconds_f(), v8_marked_bytes / KB as usize, v8_marked_bytes_limit / KB as usize, v8_time.in_milliseconds_f(), v8_max_duration.in_milliseconds_f(), marking_speed_in_bytes_per_ms * 1e03 / MB as f64, cpp_heap_marked_bytes / KB as usize, marked_bytes_limit / KB as usize, cpp_heap_duration.in_milliseconds_f(), max_duration.in_milliseconds_f()));
            }
            self.heap.is_gc_extra_tracing_category_enabled();
        }
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.heap.isolate() }
}

// The allocation observer step size determines the LAB size when marking is on.
// Objects in the LAB are not marked until the LAB bounds are reset in marking
// steps. As a result, the concurrent marker may pick up this many bytes. If
// STEP_SIZE_WHEN_NOT_MAKING_PROGRESS is too small, we would consider marking
// objects in the LAB as making progress which means we would not finalize as
// long as we allocate objects in the LAB between steps.
const _: () = assert!(
    IncrementalMarkingSchedule::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS
        >= MAJOR_GC_YOUNG_GENERATION_ALLOCATION_OBSERVER_STEP
);
