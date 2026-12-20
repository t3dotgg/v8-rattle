// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking.cc, src/heap/incremental-marking.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::TaskPriority;
use crate::include::v8_unwinder::StateTag;
use crate::lib::algorithm::max;
use crate::lib::compare::{CmpUnspecifiedParam, le_2, lt_strong_ordering_2};
use crate::lib::hash_table::{HashNodeIsize, __hash_iterator};
use crate::lib::memory::{
    UniquePtrIncrementalMarkingJob, UniquePtrIncrementalMarkingSchedule, default_delete, make_unique_4, shared_ptr,
};
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::lib::unordered_map::{UnorderedMapIsize, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_implies};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{
    AccessMode, AllocationSpace, GarbageCollectionReason, GarbageCollector, ThreadKind,
    to_string_garbage_collection_reason,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base::incremental_marking_schedule::{IncrementalMarkingSchedule, StepInfo};
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerScope, ScopeId};
use crate::src::heap::heap::{Call, Call_2, Heap, HeapState, IterateRootsMode, PagedSpaceIterator, SkipRoot};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::incremental_marking_job::IncrementalMarkingJob;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::{
    MarkCompactCollector, MarkCompactCollectorCallOrigin, RootMarkingVisitor, StartCompactionMode,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::minor_mark_sweep::{MinorMarkSweepCollector, YoungGenerationRootMarkingVisitor};
use crate::src::heap::mutable_page::{MarkingMode, MutablePage};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::spaces::Space;
use crate::src::heap::sweeper::PauseMajorSweepingScope;
use crate::src::heap::weak_object_worklists::WeakObjects;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::objects::visitors::RootVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;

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
pub unsafe fn to_string(step_origin: StepOrigin) -> *const i8 {
    match step_origin {
        StepOrigin::V8 => c"V8".as_ptr(),
        StepOrigin::Task => c"task".as_ptr(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarking {
    pub heap: *mut Heap,
    pub major_collector: *mut MarkCompactCollector,
    pub minor_collector: *mut MinorMarkSweepCollector,
    pub weak_objects: *mut WeakObjects,
    pub current_local_marking_worklists: *mut MarkingWorklistsLocal,
    pub marking_state: *mut MarkingState,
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
    pub incremental_marking_job: UniquePtrIncrementalMarkingJob,
    pub new_generation_observer: IncrementalMarkingObserver,
    pub old_generation_observer: IncrementalMarkingObserver,
    pub background_live_bytes_mutex: Mutex,
    pub background_live_bytes: UnorderedMapIsize,
    pub schedule: shared_ptr<IncrementalMarkingSchedule>,
    pub current_trace_id: optional<usize>,
}

impl IncrementalMarking {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<IncrementalMarkingSchedule>>::destroy(&raw mut (*this).schedule);
        UnorderedMapIsize::destroy(&raw mut (*this).background_live_bytes);
        Mutex::destroy(&raw mut (*this).background_live_bytes_mutex);
        IncrementalMarkingObserver::destroy(&raw mut (*this).old_generation_observer);
        IncrementalMarkingObserver::destroy(&raw mut (*this).new_generation_observer);
        UniquePtrIncrementalMarkingJob::destroy_2::<()>(&raw mut (*this).incremental_marking_job);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for IncrementalMarking {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IncrementalMarking::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingObserver {
    pub base: AllocationObserver,
    pub incremental_marking: *mut IncrementalMarking,
}

impl IncrementalMarkingObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationObserver::destroy(this as *mut AllocationObserver); }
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
    pub unsafe fn marking_mode(this: *const Self) -> MarkingMode { (*this).marking_mode }

    #[inline]
    pub unsafe fn is_minor_marking(this: *const Self) -> bool {
        matches!((*this).marking_mode, MarkingMode::MinorMarking)
    }

    #[inline]
    pub unsafe fn is_major_marking(this: *const Self) -> bool {
        matches!((*this).marking_mode, MarkingMode::MajorMarking)
    }

    #[inline]
    pub unsafe fn is_stopped(this: *const Self) -> bool { !Self::is_marking(this) }

    #[inline]
    pub unsafe fn is_marking(this: *const Self) -> bool { !matches!((*this).marking_mode, MarkingMode::NoMarking) }

    #[inline]
    pub unsafe fn is_major_marking_complete(this: *const Self) -> bool {
        Self::is_major_marking(this) && Self::should_finalize(this)
    }

    #[inline]
    pub unsafe fn major_collection_requested(this: *const Self) -> bool {
        (*this).major_collection_requested_via_stack_guard
    }

    #[inline]
    pub unsafe fn is_compacting(this: *mut Self) -> bool { Self::is_major_marking(this) && (*this).is_compacting }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }

    #[inline]
    pub unsafe fn incremental_marking_job(this: *const Self) -> *mut IncrementalMarkingJob {
        (*this).incremental_marking_job.get()
    }

    #[inline]
    pub unsafe fn black_allocation(this: *mut Self) -> bool { (*this).black_allocation }
}

pub static INCREMENTAL_MARKING_OBSERVER_VTABLE: rt::Const<(rt::VTable<IncrementalMarkingObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarkingObserverVtable {
            destroy: IncrementalMarkingObserver::destroy,
            delete: |p0| unsafe {
                IncrementalMarkingObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            step: IncrementalMarkingObserver::step,
            get_next_step_size: |p0| unsafe { AllocationObserver::get_next_step_size(p0 as *mut AllocationObserver) },
        },
    },));

impl IncrementalMarking {
    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut MarkingState { (*this).marking_state }

    #[inline]
    pub unsafe fn local_marking_worklists(this: *const Self) -> *mut MarkingWorklistsLocal {
        (*this).current_local_marking_worklists
    }
}

pub const MAJOR_GC_YOUNG_GENERATION_ALLOCATION_OBSERVER_STEP: usize = (64 * KB) as usize;

pub const MAJOR_GC_OLD_GENERATION_ALLOCATION_OBSERVER_STEP: usize = (256 * KB) as usize;

pub const MAX_STEP_SIZE_ON_TASK: TimeDelta = TimeDelta { delta: 1000 };

pub const MAX_STEP_SIZE_ON_ALLOCATION: TimeDelta = TimeDelta { delta: 5000 };

pub const V8_ACTIVATION_THRESHOLD: usize = (8 * MB) as usize;

pub const GLOBAL_ACTIVATION_THRESHOLD: usize = (8 * MB) as usize;

pub unsafe fn get_max_duration(step_origin: StepOrigin) -> TimeDelta {
    if (*V8_FLAGS.p()).predictable.to_bool() {
        return TimeDelta::max();
    }
    match step_origin {
        StepOrigin::Task => MAX_STEP_SIZE_ON_TASK,
        StepOrigin::V8 => MAX_STEP_SIZE_ON_ALLOCATION,
    }
}

impl IncrementalMarkingObserver {
    pub unsafe fn construct(this: *mut Self, incremental_marking: *mut IncrementalMarking, step_size: isize) {
        *(this as *mut AllocationObserver) = AllocationObserver::new(step_size);
        (*this).base.vptr = &raw const INCREMENTAL_MARKING_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).incremental_marking = incremental_marking;
    }

    pub unsafe fn step(this: *mut Self, p1: i32, p2: usize, p3: usize) {
        let heap = IncrementalMarking::heap((*this).incremental_marking);
        let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(Heap::isolate(heap)));
        IncrementalMarking::advance_on_allocation((*this).incremental_marking);
    }
}

impl IncrementalMarking {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, weak_objects: *mut WeakObjects) {
        (*this).heap = heap;
        (*this).major_collector = Heap::mark_compact_collector(heap);
        (*this).minor_collector = Heap::minor_mark_sweep_collector(heap);
        (*this).weak_objects = weak_objects;
        (*this).current_local_marking_worklists = std::ptr::null_mut::<MarkingWorklistsLocal>();
        (*this).marking_state = Heap::marking_state(heap);
        (*this).start_time = TimeTicks::new();
        (*this).main_thread_marked_bytes = 0;
        (*this).bytes_marked_concurrently = 0;
        (*this).marking_mode = MarkingMode::NoMarking;
        (*this).is_compacting = false;
        (*this).black_allocation = false;
        (*this).completion_task_scheduled = false;
        (*this).completion_task_timeout = TimeTicks::new();
        (*this).major_collection_requested_via_stack_guard = false;
        (*this).incremental_marking_job = if (*V8_FLAGS.p()).incremental_marking_task.to_bool() {
            make_unique_4::<Heap, IncrementalMarkingJob>(heap)
        } else {
            UniquePtrIncrementalMarkingJob::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        };
        IncrementalMarkingObserver::construct(
            &raw mut (*this).new_generation_observer,
            this,
            MAJOR_GC_YOUNG_GENERATION_ALLOCATION_OBSERVER_STEP as isize,
        );
        IncrementalMarkingObserver::construct(
            &raw mut (*this).old_generation_observer,
            this,
            MAJOR_GC_OLD_GENERATION_ALLOCATION_OBSERVER_STEP as isize,
        );
        Mutex::construct(&raw mut (*this).background_live_bytes_mutex);
        (*this).background_live_bytes = UnorderedMapIsize::new();
        (*this).schedule = <shared_ptr<IncrementalMarkingSchedule>>::new();
        (*this).current_trace_id = optional::<usize>::new_2();
    }

    pub unsafe fn mark_black_background(this: *mut Self, obj: TaggedHeapObject, object_size: i32) {
        check!(
            MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark(
                Self::marking_state(this) as *mut MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
                obj
            ),
            c"marking_state()->TryMark(obj)"
        );
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).background_live_bytes_mutex));
        let mut t = MutablePage::from_heap_object(Self::isolate(this), obj);
        let p = UnorderedMapIsize::index_move(&raw mut (*this).background_live_bytes, &raw mut t);
        *p = (*p).wrapping_add(object_size as isize);
    }

    /// Checks whether incremental marking is safe to be started and whether it
    /// should be started.
    pub unsafe fn can_and_should_be_started(this: *const Self) -> bool {
        Self::can_be_started(this) && Heap::should_use_incremental_marking((*this).heap)
    }

    /// Checks whether incremental marking is safe to be started.
    pub unsafe fn can_be_started(this: *const Self) -> bool {
        // Only start incremental marking in a safe state:
        //   1) when incremental marking is turned on
        //   2) when we are currently not in a GC, and
        //   3) when we are currently not serializing or deserializing the heap, and
        //   4) not a shared heap.
        (*V8_FLAGS.p()).incremental_marking.to_bool()
            && matches!(Heap::gc_state((*this).heap), HeapState::NOT_IN_GC)
            && Heap::deserialization_complete((*this).heap)
            && !Isolate::serializer_enabled(Self::isolate(this))
    }

    pub unsafe fn is_below_activation_thresholds(this: *const Self) -> bool {
        Heap::old_generation_consumed_bytes((*this).heap) <= V8_ACTIVATION_THRESHOLD
            && Heap::global_consumed_bytes((*this).heap) <= GLOBAL_ACTIVATION_THRESHOLD
    }

    pub unsafe fn start(
        this: *mut Self,
        garbage_collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        reason: *const i8,
    ) {
        check!(Self::is_stopped(this), c"IsStopped()");
        check_implies!(
            matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR),
            !Heap::sweeping_in_progress((*this).heap),
            c"garbage_collector == GarbageCollector::MARK_COMPACTOR implies !heap_->sweeping_in_progress()"
        );
        check_implies!(
            matches!(garbage_collector, GarbageCollector::MINOR_MARK_SWEEPER),
            !Heap::minor_sweeping_in_progress((*this).heap),
            c"garbage_collector == GarbageCollector::MINOR_MARK_SWEEPER implies !heap_->minor_sweeping_in_progress()"
        );
        // Do not invoke can_and_should_be_started() here again because its return value
        // might change across multiple invocations (its internal state could be
        // updated concurrently from another thread between invocations).
        check!(Self::can_be_started(this), c"CanBeStarted()");
        // The "current isolate" must be set correctly so we can access pointer
        // tables.
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            let old_generation_size_mb = Heap::old_generation_size_of_objects(Self::heap(this)) / MB as usize;
            let old_generation_waste_mb = Heap::old_generation_wasted_bytes(Self::heap(this)) / MB as usize;
            let old_generation_allocated_mb = old_generation_size_mb + old_generation_waste_mb;
            let old_generation_limit_mb =
                HeapLimits::old_generation_allocation_limit(Heap::limits(Self::heap(this))) / MB as usize;
            let old_generation_slack_mb: usize = if old_generation_allocated_mb > old_generation_limit_mb {
                0
            } else {
                old_generation_limit_mb.wrapping_sub(old_generation_allocated_mb)
            };
            let global_size_mb = Heap::global_size_of_objects(Self::heap(this)) / MB as usize;
            let global_waste_mb = Heap::global_wasted_bytes(Self::heap(this)) / MB as usize;
            let global_allocated_mb = global_size_mb + global_waste_mb;
            let global_limit_mb = HeapLimits::global_allocation_limit(Heap::limits(Self::heap(this))) / MB as usize;
            let global_slack_mb: usize = if global_allocated_mb > global_limit_mb {
                0
            } else {
                global_limit_mb.wrapping_sub(global_allocated_mb)
            };
            Isolate::print_with_timestamp(Self::isolate(this), c"[IncrementalMarking] Start (%s): (size/waste/limit/slack) v8: %zuMB / %zuMB / %zuMB / %zuMB global: %zuMB / %zuMB / %zuMB / %zuMB\n".as_ptr(), rt::va!(to_string_garbage_collection_reason(gc_reason), old_generation_size_mb, old_generation_waste_mb, old_generation_limit_mb, old_generation_slack_mb, global_size_mb, global_waste_mb, global_limit_mb, global_slack_mb));
        }
        let counters = Isolate::counters(Self::isolate(this));
        let is_major = matches!(garbage_collector, GarbageCollector::MARK_COMPACTOR);
        if is_major {
            // Reasons are only reported for major GCs
            Histogram::add_sample(Counters::incremental_marking_reason(counters), gc_reason as i32);
        }
        rt::object!(
            incremental_marking_scope = NestedTimedHistogramScope::construct(
                if is_major {
                    Counters::gc_incremental_marking_start(counters)
                } else {
                    Counters::gc_minor_incremental_marking_start(counters)
                },
                std::ptr::null_mut::<Isolate>()
            )
        );
        let scope_id: ScopeId =
            if is_major { ScopeId::MC_INCREMENTAL_START } else { ScopeId::MINOR_MS_INCREMENTAL_START };
        optional::<usize>::emplace(
            &raw mut (*this).current_trace_id,
            &mut (this as usize ^ GCTracer::current_epoch(Heap::tracer((*this).heap)) as usize),
        );
        let _gc_tracer_scope =
            rt::scoped(GCTracerScope::with_thread_kind(Heap::tracer(Self::heap(this)), scope_id, ThreadKind::Main));
        GCTracer::notify_incremental_marking_start(Heap::tracer((*this).heap));
        (*this).start_time = TimeTicks::now();
        (*this).completion_task_scheduled = false;
        (*this).completion_task_timeout = TimeTicks::new();
        (*this).main_thread_marked_bytes = 0;
        (*this).bytes_marked_concurrently = 0;
        if is_major {
            Self::start_marking_major(this);
        } else {
            Self::start_marking_minor(this);
        }
    }

    pub unsafe fn mark_roots(this: *mut Self) {
        if Self::is_major_marking(this) {
            rt::object!(root_visitor = RootMarkingVisitor::construct(Heap::mark_compact_collector((*this).heap)));
            Heap::iterate_roots(
                (*this).heap,
                root_visitor as *mut RootVisitor,
                EnumSet::<SkipRoot, i32> { bits: 692, _of: std::marker::PhantomData },
                IterateRootsMode::MainIsolate,
            );
        } else {
            rt::object!(
                root_visitor =
                    YoungGenerationRootMarkingVisitor::construct(Heap::minor_mark_sweep_collector((*this).heap))
            );
            Heap::iterate_roots(
                (*this).heap,
                root_visitor as *mut RootVisitor,
                EnumSet::<SkipRoot, i32> { bits: 703, _of: std::marker::PhantomData },
                IterateRootsMode::MainIsolate,
            );
            GlobalHandles::iterate_young_strong_and_dependent_roots(
                Isolate::global_handles(Self::isolate(this)),
                root_visitor as *mut RootVisitor,
            );
        }
    }

    pub unsafe fn mark_roots_for_testing(this: *mut Self) { Self::mark_roots(this); }

    pub unsafe fn start_marking_major(this: *mut Self) {
        if Isolate::serializer_enabled(Self::isolate(this)) {
            // Black allocation currently starts when we start incremental marking,
            // but we cannot enable black allocation while deserializing. Hence, we
            // have to delay the start of incremental marking in that case.
            if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
                Isolate::print_with_timestamp(
                    Self::isolate(this),
                    c"[IncrementalMarking] Start delayed - serializer\n".as_ptr(),
                    rt::va!(),
                );
            }
            return;
        }
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Start marking\n".as_ptr(),
                rt::va!(),
            );
        }
        Heap::invoke_incremental_marking_prologue_callbacks((*this).heap);
        // Free all existing LABs in the heap such that selecting evacuation
        // candidates does not need to deal with LABs on a page. While we don't need
        // this for correctness, we want to avoid creating additional work for
        // evacuation.
        Heap::free_linear_allocation_areas((*this).heap);
        YoungPendingAllocations::reset_version(Heap::young_pending_allocations((*this).heap));
        (*this).is_compacting =
            MarkCompactCollector::start_compaction((*this).major_collector, StartCompactionMode::Incremental);
        // The schedule is acquired for CppHeap as well. Initialize it early.
        <shared_ptr<IncrementalMarkingSchedule>>::assign_unique_ptr::<
            UniquePtrIncrementalMarkingSchedule,
            default_delete<IncrementalMarkingSchedule>,
        >(
            &raw mut (*this).schedule,
            &mut rt::scoped(IncrementalMarkingSchedule::create((*V8_FLAGS.p()).predictable.to_bool())).0,
        );
        IncrementalMarkingSchedule::notify_incremental_marking_start((*this).schedule.arrow());
        if (*V8_FLAGS.p()).incremental_marking_unified_schedule.to_bool() {
            MarkCompactCollector::start_marking(
                (*this).major_collector,
                <shared_ptr<IncrementalMarkingSchedule>>::new_copy((*this).schedule),
            );
        } else {
            MarkCompactCollector::start_marking(
                (*this).major_collector,
                <shared_ptr<IncrementalMarkingSchedule>>::new(),
            );
        }
        (*this).current_local_marking_worklists =
            MarkCompactCollector::local_marking_worklists((*this).major_collector);
        (*this).marking_mode = MarkingMode::MajorMarking;
        Heap::set_is_marking_flag((*this).heap, true);
        MarkingBarrier::activate_all(Self::heap(this), (*this).is_compacting);
        TracedHandles::set_is_marking(Isolate::traced_handles(Self::isolate(this)), true);
        Self::start_black_allocation(this);
        {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(Self::heap(this)),
                ScopeId::MC_MARK_ROOTS,
                ThreadKind::Main,
            ));
            Self::mark_roots(this);
        }
        if (*V8_FLAGS.p()).concurrent_marking.to_bool() && !Heap::is_tearing_down((*this).heap) {
            ConcurrentMarking::try_schedule_job(
                Heap::concurrent_marking((*this).heap),
                GarbageCollector::MARK_COMPACTOR,
                TaskPriority::UserVisible,
            );
        }
        // Ready to start incremental marking.
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(Self::isolate(this), c"[IncrementalMarking] Running\n".as_ptr(), rt::va!());
        }
        {
            // `start_marking()` may call back into V8 in corner cases, requiring that
            // marking (including write barriers) is fully set up.
            let _gc_tracer_scope_2 = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(Self::heap(this)),
                ScopeId::MC_MARK_EMBEDDER_PROLOGUE,
                ThreadKind::Main,
            ));
            CppHeap::start_marking(CppHeap::from(Heap::cpp_heap(Self::heap(this))));
        }
        Heap::invoke_incremental_marking_epilogue_callbacks((*this).heap);
        HeapAllocator::add_allocation_observer(
            Heap::allocator((*this).heap),
            &raw mut (*this).old_generation_observer as *mut AllocationObserver,
            &raw mut (*this).new_generation_observer as *mut AllocationObserver,
        );
        if !Self::incremental_marking_job(this).is_null() {
            IncrementalMarkingJob::schedule_task(Self::incremental_marking_job(this));
        }
    }

    pub unsafe fn start_marking_minor(this: *mut Self) {
        // Removed serializer_enabled() check because we don't do black allocation.

        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"[IncrementalMarking] (MinorMS) Start marking\n".as_ptr(),
                rt::va!(),
            );
        }
        Heap::free_linear_allocation_areas((*this).heap);
        YoungPendingAllocations::reset_version(Heap::young_pending_allocations((*this).heap));
        // We only reach this code if Heap::should_use_background_threads() returned
        // true. So we can force the use of background threads here.
        MinorMarkSweepCollector::start_marking((*this).minor_collector, true);
        (*this).current_local_marking_worklists =
            MinorMarkSweepCollector::local_marking_worklists((*this).minor_collector);
        (*this).marking_mode = MarkingMode::MinorMarking;
        Heap::set_is_minor_marking_flag((*this).heap, true);
        {
            rt::object!(pause_sweeping_scope = PauseMajorSweepingScope::construct(Heap::sweeper((*this).heap)));
            MarkingBarrier::activate_young(Self::heap(this));
        }
        {
            let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
                Heap::tracer(Self::heap(this)),
                ScopeId::MINOR_MS_MARK_INCREMENTAL_SEED,
                ThreadKind::Main,
            ));
            Self::mark_roots(this);
        }
        if (*V8_FLAGS.p()).concurrent_minor_ms_marking.to_bool() && !Heap::is_tearing_down((*this).heap) {
            MarkingWorklistsLocal::publish_work(Self::local_marking_worklists(this));
            ConcurrentMarking::try_schedule_job(
                Heap::concurrent_marking((*this).heap),
                GarbageCollector::MINOR_MARK_SWEEPER,
                TaskPriority::UserVisible,
            );
        }
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"[IncrementalMarking] (MinorMS) Running\n".as_ptr(),
                rt::va!(),
            );
        }
        // Allocation observers are not currently used by MinorMS because we don't
        // do incremental marking.
    }

    pub unsafe fn start_black_allocation(this: *mut Self) {
        (*this).black_allocation = true;
        if FlagValues::BLACK_ALLOCATED_PAGES.to_bool() {
            HeapAllocator::free_linear_allocation_areas_and_reset_free_lists(Heap::allocator(Self::heap(this)));
        } else {
            HeapAllocator::mark_linear_allocation_areas_black(Heap::allocator(Self::heap(this)));
        }
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::iterate_shared_space_and_client_isolates::<IncrementalMarkingStartBlackAllocationClosure>(
                Isolate::global_safepoint(Self::isolate(this)),
                IncrementalMarkingStartBlackAllocationClosure { _empty: 0 },
            );
        }
        IsolateSafepoint::iterate_local_heaps::<IncrementalMarkingStartBlackAllocationClosure_2>(
            Heap::safepoint(Self::heap(this)),
            IncrementalMarkingStartBlackAllocationClosure_2 { _empty: 0 },
        );
        Self::start_pointer_table_black_allocation(this);
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Black allocation started\n".as_ptr(),
                rt::va!(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingStartBlackAllocationClosure {
    pub _empty: u8,
}

impl IncrementalMarkingStartBlackAllocationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        if FlagValues::BLACK_ALLOCATED_PAGES.to_bool() {
            Heap::free_shared_linear_allocation_areas_and_reset_free_lists(Isolate::heap(client));
        } else {
            Heap::mark_shared_linear_allocation_areas_black(Isolate::heap(client));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingStartBlackAllocationClosure_2 {
    pub _empty: u8,
}

impl IncrementalMarkingStartBlackAllocationClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        if FlagValues::BLACK_ALLOCATED_PAGES.to_bool() {
            // The freelists of the underlying spaces must anyway be empty after the
            // first call to free_linear_allocation_areas_and_reset_free_lists(). However,
            // don't call free_linear_allocation_areas(), since it also frees the
            // shared-space areas.
            LocalHeap::free_linear_allocation_areas_and_reset_free_lists(local_heap);
        } else {
            LocalHeap::mark_linear_allocation_areas_black(local_heap);
        }
    }
}

impl Call for IncrementalMarkingStartBlackAllocationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) {
        IncrementalMarkingStartBlackAllocationClosure::call(this, client)
    }
}

impl Call_2 for IncrementalMarkingStartBlackAllocationClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        IncrementalMarkingStartBlackAllocationClosure_2::call(this, local_heap)
    }
}

impl IncrementalMarking {
    pub unsafe fn finish_black_allocation(this: *mut Self) {
        if !(*this).black_allocation {
            return;
        }
        // Don't fixup the marking bitmaps of the black allocated pages, since the
        // concurrent marker may still be running and will access the page flags.
        (*this).black_allocation = false;
        Self::stop_pointer_table_black_allocation(this);
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Black allocation finished\n".as_ptr(),
                rt::va!(),
            );
        }
    }

    pub unsafe fn start_pointer_table_black_allocation(this: *mut Self) {
        ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
            Heap::old_external_pointer_space(Self::heap(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
            true,
        );
        ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::set_allocate_black(
            Heap::cpp_heap_pointer_space(Self::heap(this))
                as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
            true,
        );
        ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
            Heap::trusted_pointer_space(Self::heap(this)),
            true,
        );
        ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::set_allocate_black(
            Heap::js_dispatch_table_space(Self::heap(this)),
            true,
        );
        // Enable black allocation for shared spaces we own.
        if Isolate::owns_shareable_data(Self::isolate(this)) {
            ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
                Isolate::shared_external_pointer_space(Self::isolate(this))
                    as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                true,
            );
            ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
                Isolate::shared_trusted_pointer_space(Self::isolate(this)),
                true,
            );
        }
    }

    pub unsafe fn stop_pointer_table_black_allocation(this: *mut Self) {
        ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
            Heap::old_external_pointer_space(Self::heap(this))
                as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
            false,
        );
        ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::set_allocate_black(
            Heap::cpp_heap_pointer_space(Self::heap(this))
                as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
            false,
        );
        ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
            Heap::trusted_pointer_space(Self::heap(this)),
            false,
        );
        ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::set_allocate_black(
            Heap::js_dispatch_table_space(Self::heap(this)),
            false,
        );
        // Disable black allocation for shared spaces we own.
        if Isolate::owns_shareable_data(Self::isolate(this)) {
            ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
                Isolate::shared_external_pointer_space(Self::isolate(this))
                    as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                false,
            );
            ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
                Isolate::shared_trusted_pointer_space(Self::isolate(this)),
                false,
            );
        }
    }

    /// Returns the actual used time and actually marked bytes.
    pub unsafe fn cpp_heap_step(
        this: *mut Self,
        max_duration: TimeDelta,
        marked_bytes_limit: optional<usize>,
        step_origin: StepOrigin,
    ) -> pair<TimeDelta, usize> {
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap));
        if !HeapBase::incremental_marking_supported(cpp_heap as *const HeapBase) {
            return pair::<TimeDelta, usize>::new_time_delta();
        }
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer(Self::heap(this)),
            ScopeId::MC_INCREMENTAL_EMBEDDER_TRACING,
            ThreadKind::Main,
        ));
        let start = TimeTicks::now();
        CppHeap::advance_marking(
            cpp_heap,
            max_duration,
            marked_bytes_limit,
            if matches!(step_origin, StepOrigin::Task) {
                EmbedderStackState::NoHeapPointers
            } else {
                EmbedderStackState::MayContainHeapPointers
            },
        );
        pair::with_u1(TimeTicks::now().base.sub(start), CppHeap::last_bytes_marked(cpp_heap))
    }

    /// Returns true if incremental marking was running and false otherwise.
    pub unsafe fn stop(this: *mut Self) -> bool {
        if Self::is_stopped(this) {
            return false;
        }
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            let old_generation_size_mb = (Heap::old_generation_size_of_objects(Self::heap(this)) / MB as usize) as i32;
            let old_generation_waste_mb = (Heap::old_generation_wasted_bytes(Self::heap(this)) / MB as usize) as i32;
            let old_generation_limit_mb =
                (HeapLimits::old_generation_allocation_limit(Heap::limits(Self::heap(this))) / MB as usize) as i32;
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Stopping: old generation size %dMB, waste %dMB, limit %dMB, overshoot %dMB\n"
                    .as_ptr(),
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
        if Self::is_major_marking(this) {
            HeapAllocator::remove_allocation_observer(
                Heap::allocator(Self::heap(this)),
                &raw mut (*this).old_generation_observer as *mut AllocationObserver,
                &raw mut (*this).new_generation_observer as *mut AllocationObserver,
            );
            (*this).major_collection_requested_via_stack_guard = false;
            StackGuard::clear_gc(Isolate::stack_guard(Self::isolate(this)));
        }
        (*this).marking_mode = MarkingMode::NoMarking;
        (*this).current_local_marking_worklists = std::ptr::null_mut::<MarkingWorklistsLocal>();
        OptionalDestructBaseTrue::<usize>::reset(&raw mut (*this).current_trace_id.base.base.base.base.base.base);
        Heap::set_is_marking_flag((*this).heap, false);
        Heap::set_is_minor_marking_flag((*this).heap, false);
        (*this).is_compacting = false;
        Self::finish_black_allocation(this);
        // Merge live bytes counters of background threads
        let mut begin = UnorderedMapIsize::begin(&raw mut (*this).background_live_bytes);
        let end = UnorderedMapIsize::end(&raw mut (*this).background_live_bytes);
        while !eq::<*mut MutablePage, isize>(begin, end) {
            let pair = begin.deref() as *const pair<*mut MutablePage, isize>;
            let memory_chunk = (*pair).first;
            let live_bytes = (*pair).second;
            if live_bytes != 0 {
                MutablePage::increment_live_bytes_atomically(memory_chunk, live_bytes);
            }
            __hash_map_iterator::<__hash_iterator<*mut HashNodeIsize>>::inc(&raw mut begin);
        }
        UnorderedMapIsize::clear_2(&raw mut (*this).background_live_bytes);
        <shared_ptr<IncrementalMarkingSchedule>>::reset(&raw mut (*this).schedule);
        true
    }

    pub unsafe fn old_generation_size_of_objects(this: *const Self) -> usize {
        // TODO(v8:14140): This is different to Heap::old_generation_size_of_objects() in
        // that it only considers shared space for the shared space isolate. Consider
        // adjusting the Heap version.
        let is_shared_space_isolate = Isolate::is_shared_space_isolate(Heap::isolate((*this).heap));
        let mut total: usize = 0;
        let mut spaces = PagedSpaceIterator::new((*this).heap);
        let mut space = PagedSpaceIterator::next(&raw mut spaces);
        while !space.is_null() {
            'next: {
                if matches!(BaseSpace::identity(space as *const BaseSpace), AllocationSpace::SHARED_SPACE)
                    && !is_shared_space_isolate
                {
                    break 'next;
                }
                total = total.wrapping_add(Space::size_of_objects(space as *const Space));
            }
            space = PagedSpaceIterator::next(&raw mut spaces);
        }
        total = total.wrapping_add({
            let object = Heap::lo_space((*this).heap) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object)
        });
        total = total.wrapping_add({
            let object = Heap::code_lo_space((*this).heap) as *const LargeObjectSpace;
            LargeObjectSpace::size_of_objects(object)
        });
        if !Heap::shared_lo_space((*this).heap).is_null() && is_shared_space_isolate {
            total = total.wrapping_add({
                let object = Heap::shared_lo_space((*this).heap) as *const LargeObjectSpace;
                LargeObjectSpace::size_of_objects(object)
            });
        }
        total
    }

    pub unsafe fn should_wait_for_task(this: *mut Self) -> bool {
        if !(*this).completion_task_scheduled {
            if Self::incremental_marking_job(this).is_null() {
                return false;
            }
            IncrementalMarkingJob::schedule_task(Self::incremental_marking_job(this));
            (*this).completion_task_scheduled = true;
            if !Self::try_initialize_task_timeout(this) {
                return false;
            }
        }
        let now = TimeTicks::now();
        let wait_for_task =
            lt_strong_ordering_2(now.base.cmp((*this).completion_task_timeout.base), CmpUnspecifiedParam { _empty: 0 });
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Completion: %s GC via stack guard, time left: %.1fms\n".as_ptr(),
                rt::va!(
                    if wait_for_task { c"Delaying".as_ptr() } else { c"Not delaying".as_ptr() },
                    TimeDelta::in_milliseconds_f(&(*this).completion_task_timeout.base.sub(now))
                ),
            );
        }
        Heap::is_gc_tracing_category_enabled((*this).heap);
        wait_for_task
    }

    pub unsafe fn try_initialize_task_timeout(this: *mut Self) -> bool {
        // Allowed overshoot percentage of incremental marking walltime.
        let allowed_overshoot_percent_based_on_walltime: f64 = 0.1;
        // Minimum overshoot in ms. This is used to allow moving away from stack
        // when marking was fast.
        let min_allowed_overshoot = TimeDelta { delta: 50000 };
        let now = TimeTicks::now();
        let allowed_overshoot = *max::<TimeDelta>(
            &raw const min_allowed_overshoot,
            &TimeDelta::from_milliseconds_d(
                TimeDelta::in_milliseconds_f(&now.base.sub((*this).start_time))
                    * allowed_overshoot_percent_based_on_walltime,
            ),
        );
        let optional_avg_time_to_marking_task =
            IncrementalMarkingJob::average_time_to_task(Self::incremental_marking_job(this));
        // Only allowed to delay if the recorded average exists and is below the
        // threshold.
        let mut delaying = optional_avg_time_to_marking_task.base.base.base.base.base.has_value()
            && le_2(
                (*optional::<TimeDelta>::value(&raw const optional_avg_time_to_marking_task)).cmp(allowed_overshoot),
                CmpUnspecifiedParam { _empty: 0 },
            );
        let optional_time_to_current_task =
            IncrementalMarkingJob::current_time_to_task(Self::incremental_marking_job(this));
        // Don't bother delaying if the currently scheduled task is already waiting
        // too long.
        delaying = delaying
            && (!optional_time_to_current_task.base.base.base.base.base.has_value()
                || le_2(
                    (*optional::<TimeDelta>::value(&raw const optional_time_to_current_task)).cmp(allowed_overshoot),
                    CmpUnspecifiedParam { _empty: 0 },
                ));
        if delaying {
            let delta: TimeDelta = if !optional_time_to_current_task.base.base.base.base.base.has_value() {
                allowed_overshoot
            } else {
                allowed_overshoot.sub(*optional::<TimeDelta>::value(&raw const optional_time_to_current_task))
            };
            (*this).completion_task_timeout = now.base.add(delta);
        }
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            Isolate::print_with_timestamp(Self::isolate(this), c"[IncrementalMarking] Completion: %s GC via stack guard, avg time to task: %.1fms, current time to task: %.1fms allowed overshoot: %.1fms\n".as_ptr(), rt::va!(if delaying { c"Delaying".as_ptr() } else { c"Not delaying".as_ptr() }, if optional_avg_time_to_marking_task.base.base.base.base.base.has_value() { TimeDelta::in_milliseconds_f(optional::<TimeDelta>::arrow_2(&raw const optional_avg_time_to_marking_task)) } else { f32::NAN as f64 }, if optional_time_to_current_task.base.base.base.base.base.has_value() { TimeDelta::in_milliseconds_f(optional::<TimeDelta>::arrow_2(&raw const optional_time_to_current_task)) } else { f32::NAN as f64 }, TimeDelta::in_milliseconds_f(&raw const allowed_overshoot)));
        }
        Heap::is_gc_tracing_category_enabled((*this).heap);
        delaying
    }

    pub unsafe fn get_scheduled_bytes(this: *mut Self, step_origin: StepOrigin) -> usize {
        Self::fetch_bytes_marked_concurrently(this);
        // TODO(v8:14140): Consider the size including young generation here as well
        // as the full marker marks both the young and old generations.
        let mut estimated_live_bytes = Self::old_generation_size_of_objects(this);
        if (*V8_FLAGS.p()).incremental_marking_unified_schedule.to_bool() {
            estimated_live_bytes =
                estimated_live_bytes.wrapping_add(CppHeap::used_size(CppHeap::from(Heap::cpp_heap((*this).heap))));
        }
        let marked_bytes_limit = IncrementalMarkingSchedule::get_next_incremental_step_duration(
            (*this).schedule.arrow(),
            estimated_live_bytes,
        );
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
            let step_info = IncrementalMarkingSchedule::get_current_step_info((*this).schedule.arrow());
            Isolate::print_with_timestamp(Self::isolate(this), c"[IncrementalMarking] Schedule: %zuKB to mark, origin: %s, elapsed: %.1f, marked: %zuKB (mutator: %zuKB, concurrent %zuKB), expected marked: %zuKB, estimated live: %zuKB, schedule delta: %+liKB\n".as_ptr(), rt::va!(marked_bytes_limit / KB as usize, to_string(step_origin), TimeDelta::in_milliseconds_f(&raw const step_info.elapsed_time), StepInfo::marked_bytes(&raw const step_info) / KB as usize, step_info.mutator_marked_bytes / KB as usize, step_info.concurrent_marked_bytes / KB as usize, step_info.expected_marked_bytes / KB as usize, step_info.estimated_live_bytes / KB as usize, StepInfo::scheduled_delta_bytes(&raw const step_info) / KB as isize));
        }
        marked_bytes_limit
    }

    /// Performs incremental marking step and finalizes marking if complete.
    pub unsafe fn advance_and_finalize_if_complete(this: *mut Self) {
        let max_bytes_to_process = Self::get_scheduled_bytes(this, StepOrigin::Task);
        Self::step(this, get_max_duration(StepOrigin::Task), max_bytes_to_process, StepOrigin::Task);
        if Self::is_major_marking_complete(this) {
            Heap::finalize_incremental_marking_atomically(
                Self::heap(this),
                GarbageCollectionReason::FinalizeMarkingViaTask,
            );
        }
    }

    /// Performs incremental marking step and finalizes marking if the stack guard
    /// was already armed. If marking is complete but the stack guard wasn't armed
    /// yet, a finalization task is scheduled.
    pub unsafe fn advance_and_finalize_if_necessary(this: *mut Self) {
        if !Self::is_major_marking(this) {
            return;
        }
        Self::advance_on_allocation(this);
        if (*this).major_collection_requested_via_stack_guard && Self::is_major_marking_complete(this) {
            Heap::finalize_incremental_marking_atomically(
                Self::heap(this),
                GarbageCollectionReason::FinalizeMarkingViaStackGuard,
            );
        }
    }

    /// Performs incremental marking step for unit tests.
    pub unsafe fn advance_for_testing(this: *mut Self, max_duration: TimeDelta, max_bytes_to_mark: usize) {
        Self::step(this, max_duration, max_bytes_to_mark, StepOrigin::V8);
    }

    /// Performs incremental marking step and schedules job for finalization if
    /// marking completes.
    pub unsafe fn advance_on_allocation(this: *mut Self) {
        let max_bytes_to_process = Self::get_scheduled_bytes(this, StepOrigin::V8);
        Self::step(this, get_max_duration(StepOrigin::V8), max_bytes_to_process, StepOrigin::V8);
        // Bail out when an AlwaysAllocateScope is active as the assumption is that
        // there's no GC being triggered. Check this condition at last position to
        // allow a completion task to be scheduled.
        if Self::is_major_marking_complete(this)
            && !Self::should_wait_for_task(this)
            && !Heap::always_allocate(Self::heap(this))
        {
            // When completion task isn't run soon enough, fall back to stack guard to
            // force completion.
            (*this).major_collection_requested_via_stack_guard = true;
            StackGuard::request_gc(Isolate::stack_guard(Self::isolate(this)));
        }
    }

    pub unsafe fn should_finalize(this: *const Self) -> bool {
        let cpp_heap = CppHeap::from(Heap::cpp_heap((*this).heap)) as *const CppHeap;
        MarkingWorklistsLocal::is_empty(MarkCompactCollector::local_marking_worklists(Heap::mark_compact_collector(
            Self::heap(this),
        ))) && CppHeap::should_finalize_incremental_marking(cpp_heap)
    }

    /// Fetches marked byte counters from the concurrent marker.
    pub unsafe fn fetch_bytes_marked_concurrently(this: *mut Self) {
        if !(*V8_FLAGS.p()).concurrent_marking.to_bool() {
            return;
        }
        let current_bytes_marked_concurrently =
            ConcurrentMarking::total_marked_bytes(Heap::concurrent_marking(Self::heap(this)));
        // The concurrent_marking()->total_marked_bytes() is not monotonic for a
        // short period of time when a concurrent marking task is finishing.
        if current_bytes_marked_concurrently > (*this).bytes_marked_concurrently {
            let delta = current_bytes_marked_concurrently.wrapping_sub((*this).bytes_marked_concurrently);
            IncrementalMarkingSchedule::add_concurrently_marked_bytes((*this).schedule.arrow(), delta);
            (*this).bytes_marked_concurrently = current_bytes_marked_concurrently;
        }
    }

    pub unsafe fn step(
        this: *mut Self,
        max_duration: TimeDelta,
        mut marked_bytes_limit: usize,
        step_origin: StepOrigin,
    ) {
        rt::object!(
            incremental_marking_scope = NestedTimedHistogramScope::construct(
                Counters::gc_incremental_marking(Isolate::counters(Self::isolate(this))),
                std::ptr::null_mut::<Isolate>()
            )
        );
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::MC_INCREMENTAL,
            ThreadKind::Main,
        ));
        let start = TimeTicks::now();
        if (*V8_FLAGS.p()).concurrent_marking.to_bool() {
            // It is safe to merge back all objects that were on hold to the shared
            // work list at Step because we are at a safepoint where all objects
            // are properly initialized. The exception is the last allocated object
            // before invoking an AllocationObserver. This allocation had no way to
            // escape and get marked though.
            MarkingWorklistsLocal::merge_on_hold(Self::local_marking_worklists(this));
            MarkCompactCollector::maybe_enable_background_threads_in_cycle(
                Heap::mark_compact_collector(Self::heap(this)),
                MarkCompactCollectorCallOrigin::IncrementalMarkingStep,
            );
        }
        if matches!(step_origin, StepOrigin::Task) {
            // We cannot publish the pending allocations for V8 step origin because the
            // last object was allocated before invoking the step.
            Heap::publish_main_thread_pending_allocations(Self::heap(this));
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
        let mut cpp_heap_marked_bytes_limit = optional::<usize>::new_2();
        if (*V8_FLAGS.p()).incremental_marking_unified_schedule.to_bool() {
            optional::<usize>::emplace(&raw mut cpp_heap_marked_bytes_limit, &raw mut marked_bytes_limit);
        }
        let pair { first: cpp_heap_duration, second: cpp_heap_marked_bytes } =
            Self::cpp_heap_step(this, max_duration, cpp_heap_marked_bytes_limit, step_origin);
        // Add an optional V8 step if we are not exceeding our limits.
        let mut v8_marked_bytes: usize = 0;
        let mut v8_time = TimeDelta::new();
        if lt_strong_ordering_2(cpp_heap_duration.cmp(max_duration), CmpUnspecifiedParam { _empty: 0 })
            && (!(*V8_FLAGS.p()).incremental_marking_unified_schedule.to_bool()
                || cpp_heap_marked_bytes < marked_bytes_limit)
        {
            let v8_start = TimeTicks::now();
            let v8_marked_bytes_limit: usize = if (*V8_FLAGS.p()).incremental_marking_unified_schedule.to_bool() {
                marked_bytes_limit.wrapping_sub(cpp_heap_marked_bytes)
            } else {
                marked_bytes_limit
            };
            v8_marked_bytes = MarkCompactCollector::process_marking_worklist_default(
                (*this).major_collector,
                max_duration.sub(cpp_heap_duration),
                v8_marked_bytes_limit,
            )
            .first;
            v8_time = TimeTicks::now().base.sub(v8_start);
            GCTracer::add_incremental_marking_step(
                Heap::tracer((*this).heap),
                TimeDelta::in_milliseconds_f(&raw const v8_time),
                v8_marked_bytes,
            );
        }
        if (*V8_FLAGS.p()).concurrent_marking.to_bool() {
            MarkingWorklistsLocal::share_work(Self::local_marking_worklists(this));
            ConcurrentMarking::reschedule_job_if_needed(
                Heap::concurrent_marking((*this).heap),
                GarbageCollector::MARK_COMPACTOR,
                TaskPriority::UserVisible,
            );
        }
        if (*V8_FLAGS.p()).trace_incremental_marking.to_bool()
            || Heap::is_gc_extra_tracing_category_enabled((*this).heap)
        {
            let v8_max_duration = max_duration.sub(cpp_heap_duration);
            let v8_marked_bytes_limit: usize = if marked_bytes_limit > cpp_heap_marked_bytes {
                marked_bytes_limit.wrapping_sub(cpp_heap_marked_bytes)
            } else {
                0
            };
            let overall_duration = TimeTicks::now().base.sub(start);
            let marking_speed_in_bytes_per_ms =
                GCTracer::incremental_marking_speed_in_bytes_per_millisecond(Heap::tracer(Self::heap(this)));
            if (*V8_FLAGS.p()).trace_incremental_marking.to_bool() {
                Isolate::print_with_timestamp(Self::isolate(this), c"[IncrementalMarking] Step: origin: %s overall: %.1fms V8: %zuKB (%zuKB), %.1fms (%.1fms), %.1fMB/s CppHeap: %zuKB (%zuKB), %.1fms (%.1fms)\n".as_ptr(), rt::va!(to_string(step_origin), TimeDelta::in_milliseconds_f(&raw const overall_duration), v8_marked_bytes / KB as usize, v8_marked_bytes_limit / KB as usize, TimeDelta::in_milliseconds_f(&raw const v8_time), TimeDelta::in_milliseconds_f(&raw const v8_max_duration), marking_speed_in_bytes_per_ms * 1e03 / MB as f64, cpp_heap_marked_bytes / KB as usize, marked_bytes_limit / KB as usize, TimeDelta::in_milliseconds_f(&raw const cpp_heap_duration), TimeDelta::in_milliseconds_f(&raw const max_duration)));
            }
            Heap::is_gc_extra_tracing_category_enabled((*this).heap);
        }
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap) }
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
