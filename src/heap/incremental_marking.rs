// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking.cc, src/heap/incremental-marking.h

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::task_priority;
use crate::lib::__algorithm::max::max_TimeDelta;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_013d};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_IncrementalMarkingJob;
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::lib::__tuple::ignore::ignore_;
use crate::lib::__utility::pair::pair;
use crate::lib::tuple::{
    tie_usize_ref___ignore_type_ref_1142, tuple_TimeDelta_ref_usize_ref, tuple_usize_ref___ignore_type_ref,
};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_MutablePage_ptr_55cf};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{
    GarbageCollectionReason, GarbageCollector, SHARED_SPACE, ToString_GarbageCollectionReason,
    garbage_collection_reason, garbage_collector, thread_kind,
};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_IncrementalMarkingJob_0;
use crate::src::copies::lib::tuple::tie_TimeDelta_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base::incremental_marking_schedule::{
    IncrementalMarkingSchedule, IncrementalMarkingSchedule_StepInfo,
};
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarking;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope, GCTracer_Scope_ScopeId};
use crate::src::heap::heap::{Heap, PagedSpaceIterator, heap_iterate_roots_mode};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::incremental_marking_job::IncrementalMarkingJob;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::{
    MarkCompactCollector, RootMarkingVisitor, mark_compact_collector_call_origin,
    mark_compact_collector_start_compaction_mode,
};
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::minor_mark_sweep::{MinorMarkSweepCollector, YoungGenerationRootMarkingVisitor};
use crate::src::heap::mutable_page::{MarkingMode, MutablePage, marking_mode};
use crate::src::heap::pending_allocations::YoungPendingAllocations;
use crate::src::heap::safepoint::{GlobalSafepoint, IsolateSafepoint};
use crate::src::heap::spaces::Space;
use crate::src::heap::sweeper::Sweeper_PauseMajorSweepingScope;
use crate::src::heap::weak_object_worklists::WeakObjects;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::objects::visitors::RootVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_entity_table::ExternalEntityTable_Space;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;

pub const kMajorGCYoungGenerationAllocationObserverStep: usize = (64 * KB) as usize;

pub const kMajorGCOldGenerationAllocationObserverStep: usize = (256 * KB) as usize;

pub const kMaxStepSizeOnTask: TimeDelta = TimeDelta { delta_: 1000 };

pub const kMaxStepSizeOnAllocation: TimeDelta = TimeDelta { delta_: 5000 };

pub const kV8ActivationThreshold: usize = (8 * MB) as usize;

pub const kGlobalActivationThreshold: usize = (8 * MB) as usize;

pub unsafe fn GetMaxDuration(step_origin: StepOrigin) -> TimeDelta {
    if (*v8_flags.p()).predictable.to_bool() {
        return TimeDelta::Max();
    }
    match step_origin {
        step_origin::kTask => return kMaxStepSizeOnTask,
        step_origin::kV8 => return kMaxStepSizeOnAllocation,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl IncrementalMarking_Observer {
    pub unsafe fn ctor(this: *mut Self, incremental_marking: *mut IncrementalMarking, step_size: isize) {
        *(this as *mut AllocationObserver) = AllocationObserver::new(step_size);
        (*this).base.vptr = &raw const IncrementalMarking_Observer_VTABLE.0.0.slots as *const rt::Table;
        (*this).incremental_marking_ = incremental_marking;
    }

    pub unsafe fn Step(this: *mut Self, p1: i32, p2: usize, p3: usize) {
        let heap = IncrementalMarking::heap((*this).incremental_marking_);
        let _state = rt::scoped(VMState::<1>::new(Heap::isolate(heap)));
        IncrementalMarking::AdvanceOnAllocation((*this).incremental_marking_);
    }
}

impl IncrementalMarking {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, weak_objects: *mut WeakObjects) {
        (*this).heap_ = heap;
        (*this).major_collector_ = Heap::mark_compact_collector(heap);
        (*this).minor_collector_ = Heap::minor_mark_sweep_collector(heap);
        (*this).weak_objects_ = weak_objects;
        (*this).current_local_marking_worklists_ = std::ptr::null_mut::<MarkingWorklists_Local>();
        (*this).marking_state_ = Heap::marking_state(heap);
        (*this).start_time_ = TimeTicks::new();
        (*this).main_thread_marked_bytes_ = 0;
        (*this).bytes_marked_concurrently_ = 0;
        (*this).marking_mode_ = marking_mode::kNoMarking;
        (*this).is_compacting_ = false;
        (*this).black_allocation_ = false;
        (*this).completion_task_scheduled_ = false;
        (*this).completion_task_timeout_ = TimeTicks::new();
        (*this).major_collection_requested_via_stack_guard_ = false;
        (*this).incremental_marking_job_ = if (*v8_flags.p()).incremental_marking_task.to_bool() {
            make_unique_IncrementalMarkingJob_0(heap)
        } else {
            unique_ptr_IncrementalMarkingJob::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        };
        IncrementalMarking_Observer::ctor(
            &raw mut (*this).new_generation_observer_,
            this,
            kMajorGCYoungGenerationAllocationObserverStep as isize,
        );
        IncrementalMarking_Observer::ctor(
            &raw mut (*this).old_generation_observer_,
            this,
            kMajorGCOldGenerationAllocationObserverStep as isize,
        );
        Mutex::ctor(&raw mut (*this).background_live_bytes_mutex_);
        (*this).background_live_bytes_ = unordered_map_MutablePage_ptr_55cf::new();
        (*this).schedule_ = shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::__Cr_new_2f63b();
        (*this).current_trace_id_ = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
    }

    pub unsafe fn MarkBlackBackground(this: *mut Self, obj: Tagged_HeapObject, object_size: i32) {
        rt::check!(
            MarkingStateBase::<MarkingState, 0>::TryMark(
                Self::marking_state(this) as *mut MarkingStateBase<MarkingState, 0>,
                obj
            ),
            V8_Fatal,
            c"marking_state()->TryMark(obj)"
        );
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).background_live_bytes_mutex_));
        let mut t_2 = MutablePage::FromHeapObject(Self::isolate(this), obj);
        let p_1 = unordered_map_MutablePage_ptr_55cf::__Cr_op_index_MutablePage_ptr_ref_75c14(
            &raw mut (*this).background_live_bytes_,
            &raw mut t_2,
        );
        *p_1 = (*p_1).wrapping_add(object_size as isize);
    }

    /// Checks whether incremental marking is safe to be started and whether it
    /// should be started.
    pub unsafe fn CanAndShouldBeStarted(this: *const Self) -> bool {
        Self::CanBeStarted(this) && Heap::ShouldUseIncrementalMarking((*this).heap_)
    }

    /// Checks whether incremental marking is safe to be started.
    pub unsafe fn CanBeStarted(this: *const Self) -> bool {
        // Only start incremental marking in a safe state:
        //   1) when incremental marking is turned on
        //   2) when we are currently not in a GC, and
        //   3) when we are currently not serializing or deserializing the heap, and
        //   4) not a shared heap.
        (*v8_flags.p()).incremental_marking.to_bool()
            && Heap::gc_state((*this).heap_) == Heap::NOT_IN_GC
            && Heap::deserialization_complete((*this).heap_)
            && !Isolate::serializer_enabled(Self::isolate(this))
    }

    pub unsafe fn IsBelowActivationThresholds(this: *const Self) -> bool {
        Heap::OldGenerationConsumedBytes((*this).heap_) <= kV8ActivationThreshold
            && Heap::GlobalConsumedBytes((*this).heap_) <= kGlobalActivationThreshold
    }

    pub unsafe fn Start(
        this: *mut Self,
        garbage_collector: GarbageCollector,
        gc_reason: GarbageCollectionReason,
        reason: *const i8,
    ) {
        rt::check!(Self::IsStopped(this), V8_Fatal, c"IsStopped()");
        rt::check!(
            garbage_collector != garbage_collector::MARK_COMPACTOR || !Heap::sweeping_in_progress((*this).heap_),
            V8_Fatal,
            c"garbage_collector == GarbageCollector::MARK_COMPACTOR implies !heap_->sweeping_in_progress()"
        );
        rt::check!(
            garbage_collector != garbage_collector::MINOR_MARK_SWEEPER
                || !Heap::minor_sweeping_in_progress((*this).heap_),
            V8_Fatal,
            c"garbage_collector == GarbageCollector::MINOR_MARK_SWEEPER implies !heap_->minor_sweeping_in_progress()"
        );
        // Do not invoke CanAndShouldBeStarted() here again because its return value
        // might change across multiple invocations (its internal state could be
        // updated concurrently from another thread between invocations).
        rt::check!(Self::CanBeStarted(this), V8_Fatal, c"CanBeStarted()");
        // The "current isolate" must be set correctly so we can access pointer
        // tables.
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            let old_generation_size_mb = Heap::OldGenerationSizeOfObjects(Self::heap(this)) / MB as usize;
            let old_generation_waste_mb = Heap::OldGenerationWastedBytes(Self::heap(this)) / MB as usize;
            let old_generation_allocated_mb = old_generation_size_mb.wrapping_add(old_generation_waste_mb);
            let old_generation_limit_mb =
                HeapLimits::old_generation_allocation_limit(Heap::limits(Self::heap(this))) / MB as usize;
            let old_generation_slack_mb: usize = if old_generation_allocated_mb > old_generation_limit_mb {
                0
            } else {
                old_generation_limit_mb.wrapping_sub(old_generation_allocated_mb)
            };
            let global_size_mb = Heap::GlobalSizeOfObjects(Self::heap(this)) / MB as usize;
            let global_waste_mb = Heap::GlobalWastedBytes(Self::heap(this)) / MB as usize;
            let global_allocated_mb = global_size_mb.wrapping_add(global_waste_mb);
            let global_limit_mb = HeapLimits::global_allocation_limit(Heap::limits(Self::heap(this))) / MB as usize;
            let global_slack_mb: usize = if global_allocated_mb > global_limit_mb {
                0
            } else {
                global_limit_mb.wrapping_sub(global_allocated_mb)
            };
            Isolate::PrintWithTimestamp(Self::isolate(this), c"[IncrementalMarking] Start (%s): (size/waste/limit/slack) v8: %zuMB / %zuMB / %zuMB / %zuMB global: %zuMB / %zuMB / %zuMB / %zuMB\n".as_ptr(), rt::va!(ToString_GarbageCollectionReason(gc_reason), old_generation_size_mb, old_generation_waste_mb, old_generation_limit_mb, old_generation_slack_mb, global_size_mb, global_waste_mb, global_limit_mb, global_slack_mb));
        }
        let counters = Isolate::counters(Self::isolate(this));
        let is_major = garbage_collector == garbage_collector::MARK_COMPACTOR;
        if is_major {
            // Reasons are only reported for major GCs
            Histogram::AddSample(Counters::incremental_marking_reason(counters), gc_reason);
        }
        rt::local!(incremental_marking_scope, NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            incremental_marking_scope,
            if is_major {
                Counters::gc_incremental_marking_start(counters)
            } else {
                Counters::gc_minor_incremental_marking_start(counters)
            },
            std::ptr::null_mut::<Isolate>(),
        );
        let _incremental_marking_scope = rt::guard(incremental_marking_scope);
        let scope_id: GCTracer_Scope_ScopeId =
            if is_major { GCTracer_Scope::MC_INCREMENTAL_START } else { GCTracer_Scope::MINOR_MS_INCREMENTAL_START };
        __Cr_optional_15d95::<usize>::__Cr_emplace_T_467_7cb11(
            &raw mut (*this).current_trace_id_,
            &mut (this as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*this).heap_)) as usize),
        );
        let _gc_tracer_scope0 =
            rt::scoped(GCTracer_Scope::new(Heap::tracer(Self::heap(this)), scope_id, thread_kind::kMain));
        GCTracer::NotifyIncrementalMarkingStart(Heap::tracer((*this).heap_));
        (*this).start_time_ = TimeTicks::Now();
        (*this).completion_task_scheduled_ = false;
        (*this).completion_task_timeout_ = TimeTicks::new();
        (*this).main_thread_marked_bytes_ = 0;
        (*this).bytes_marked_concurrently_ = 0;
        if is_major {
            Self::StartMarkingMajor(this);
        } else {
            Self::StartMarkingMinor(this);
        }
    }

    pub unsafe fn MarkRoots(this: *mut Self) {
        if Self::IsMajorMarking(this) {
            rt::local!(root_visitor, RootMarkingVisitor);
            RootMarkingVisitor::ctor(root_visitor, Heap::mark_compact_collector((*this).heap_));
            let _root_visitor = rt::guard(root_visitor);
            Heap::IterateRoots(
                (*this).heap_,
                root_visitor as *mut RootVisitor,
                EnumSet::<i32, i32> { bits_: 692, _of: std::marker::PhantomData },
                heap_iterate_roots_mode::kMainIsolate,
            );
        } else {
            rt::local!(root_visitor, YoungGenerationRootMarkingVisitor);
            YoungGenerationRootMarkingVisitor::ctor(root_visitor, Heap::minor_mark_sweep_collector((*this).heap_));
            let _root_visitor_2 = rt::guard(root_visitor);
            Heap::IterateRoots(
                (*this).heap_,
                root_visitor as *mut RootVisitor,
                EnumSet::<i32, i32> { bits_: 703, _of: std::marker::PhantomData },
                heap_iterate_roots_mode::kMainIsolate,
            );
            GlobalHandles::IterateYoungStrongAndDependentRoots(
                Isolate::global_handles(Self::isolate(this)),
                root_visitor as *mut RootVisitor,
            );
        }
    }

    pub unsafe fn MarkRootsForTesting(this: *mut Self) { Self::MarkRoots(this); }

    pub unsafe fn StartMarkingMajor(this: *mut Self) {
        if Isolate::serializer_enabled(Self::isolate(this)) {
            // Black allocation currently starts when we start incremental marking,
            // but we cannot enable black allocation while deserializing. Hence, we
            // have to delay the start of incremental marking in that case.
            if (*v8_flags.p()).trace_incremental_marking.to_bool() {
                Isolate::PrintWithTimestamp(
                    Self::isolate(this),
                    c"[IncrementalMarking] Start delayed - serializer\n".as_ptr(),
                    rt::va!(),
                );
            }
            return;
        }
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Start marking\n".as_ptr(),
                rt::va!(),
            );
        }
        Heap::InvokeIncrementalMarkingPrologueCallbacks((*this).heap_);
        // Free all existing LABs in the heap such that selecting evacuation
        // candidates does not need to deal with LABs on a page. While we don't need
        // this for correctness, we want to avoid creating additional work for
        // evacuation.
        Heap::FreeLinearAllocationAreas((*this).heap_);
        YoungPendingAllocations::ResetVersion(Heap::young_pending_allocations((*this).heap_));
        (*this).is_compacting_ = MarkCompactCollector::StartCompaction(
            (*this).major_collector_,
            mark_compact_collector_start_compaction_mode::kIncremental,
        );
        // The schedule is acquired for CppHeap as well. Initialize it early.
        shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::op_assign_24fa(
            &raw mut (*this).schedule_,
            &mut rt::scoped(IncrementalMarkingSchedule::Create((*v8_flags.p()).predictable.to_bool())).0,
        );
        IncrementalMarkingSchedule::NotifyIncrementalMarkingStart((*this).schedule_.op_arrow());
        if (*v8_flags.p()).incremental_marking_unified_schedule.to_bool() {
            MarkCompactCollector::StartMarking(
                (*this).major_collector_,
                shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::__Cr_new_T_d58d3(
                    (*this).schedule_,
                ),
            );
        } else {
            MarkCompactCollector::StartMarking(
                (*this).major_collector_,
                shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::__Cr_new_2f63b(),
            );
        }
        (*this).current_local_marking_worklists_ =
            MarkCompactCollector::local_marking_worklists((*this).major_collector_);
        (*this).marking_mode_ = marking_mode::kMajorMarking;
        Heap::SetIsMarkingFlag((*this).heap_, true);
        MarkingBarrier::ActivateAll(Self::heap(this), (*this).is_compacting_);
        TracedHandles::SetIsMarking(Isolate::traced_handles(Self::isolate(this)), true);
        Self::StartBlackAllocation(this);
        {
            let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(Self::heap(this)),
                GCTracer_Scope::MC_MARK_ROOTS,
                thread_kind::kMain,
            ));
            Self::MarkRoots(this);
        }
        if (*v8_flags.p()).concurrent_marking.to_bool() && !Heap::IsTearingDown((*this).heap_) {
            ConcurrentMarking::TryScheduleJob(
                Heap::concurrent_marking((*this).heap_),
                garbage_collector::MARK_COMPACTOR,
                task_priority::kUserVisible,
            );
        }
        // Ready to start incremental marking.
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(Self::isolate(this), c"[IncrementalMarking] Running\n".as_ptr(), rt::va!());
        }
        {
            // `StartMarking()` may call back into V8 in corner cases, requiring that
            // marking (including write barriers) is fully set up.
            let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(Self::heap(this)),
                GCTracer_Scope::MC_MARK_EMBEDDER_PROLOGUE,
                thread_kind::kMain,
            ));
            CppHeap::StartMarking(CppHeap::From(Heap::cpp_heap(Self::heap(this))));
        }
        Heap::InvokeIncrementalMarkingEpilogueCallbacks((*this).heap_);
        HeapAllocator::AddAllocationObserver(
            Heap::allocator((*this).heap_),
            &raw mut (*this).old_generation_observer_ as *mut AllocationObserver,
            &raw mut (*this).new_generation_observer_ as *mut AllocationObserver,
        );
        if !Self::incremental_marking_job(this).is_null() {
            IncrementalMarkingJob::ScheduleTask(Self::incremental_marking_job(this));
        }
    }

    pub unsafe fn StartMarkingMinor(this: *mut Self) {
        // Removed serializer_enabled() check because we don't do black allocation.

        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Self::isolate(this),
                c"[IncrementalMarking] (MinorMS) Start marking\n".as_ptr(),
                rt::va!(),
            );
        }
        Heap::FreeLinearAllocationAreas((*this).heap_);
        YoungPendingAllocations::ResetVersion(Heap::young_pending_allocations((*this).heap_));
        // We only reach this code if Heap::ShouldUseBackgroundThreads() returned
        // true. So we can force the use of background threads here.
        MinorMarkSweepCollector::StartMarking((*this).minor_collector_, true);
        (*this).current_local_marking_worklists_ =
            MinorMarkSweepCollector::local_marking_worklists((*this).minor_collector_);
        (*this).marking_mode_ = marking_mode::kMinorMarking;
        Heap::SetIsMinorMarkingFlag((*this).heap_, true);
        {
            rt::local!(pause_sweeping_scope, Sweeper_PauseMajorSweepingScope);
            Sweeper_PauseMajorSweepingScope::ctor(pause_sweeping_scope, Heap::sweeper((*this).heap_));
            let _pause_sweeping_scope = rt::guard(pause_sweeping_scope);
            MarkingBarrier::ActivateYoung(Self::heap(this));
        }
        {
            let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer(Self::heap(this)),
                GCTracer_Scope::MINOR_MS_MARK_INCREMENTAL_SEED,
                thread_kind::kMain,
            ));
            Self::MarkRoots(this);
        }
        if (*v8_flags.p()).concurrent_minor_ms_marking.to_bool() && !Heap::IsTearingDown((*this).heap_) {
            MarkingWorklists_Local::PublishWork(Self::local_marking_worklists(this));
            ConcurrentMarking::TryScheduleJob(
                Heap::concurrent_marking((*this).heap_),
                garbage_collector::MINOR_MARK_SWEEPER,
                task_priority::kUserVisible,
            );
        }
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Self::isolate(this),
                c"[IncrementalMarking] (MinorMS) Running\n".as_ptr(),
                rt::va!(),
            );
        }
        // Allocation observers are not currently used by MinorMS because we don't
        // do incremental marking.
    }

    pub unsafe fn StartBlackAllocation(this: *mut Self) {
        (*this).black_allocation_ = true;
        if FlagValues::black_allocated_pages.to_bool() {
            HeapAllocator::FreeLinearAllocationAreasAndResetFreeLists(Heap::allocator(Self::heap(this)));
        } else {
            HeapAllocator::MarkLinearAllocationAreasBlack(Heap::allocator(Self::heap(this)));
        }
        if Isolate::is_shared_space_isolate(Self::isolate(this)) {
            GlobalSafepoint::internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_25495(
                Isolate::global_safepoint(Self::isolate(this)),
                IncrementalMarking_StartBlackAllocation_Lambda_383 { _empty: 0 },
            );
        }
        IsolateSafepoint::internal_IterateLocalHeaps_Lambda_Lambda_40_f5efb(
            Heap::safepoint(Self::heap(this)),
            IncrementalMarking_StartBlackAllocation_Lambda_391 { _empty: 0 },
        );
        Self::StartPointerTableBlackAllocation(this);
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Black allocation started\n".as_ptr(),
                rt::va!(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarking_StartBlackAllocation_Lambda_383 {
    pub _empty: u8,
}

impl IncrementalMarking_StartBlackAllocation_Lambda_383 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        if FlagValues::black_allocated_pages.to_bool() {
            Heap::FreeSharedLinearAllocationAreasAndResetFreeLists(Isolate::heap(client));
        } else {
            Heap::MarkSharedLinearAllocationAreasBlack(Isolate::heap(client));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarking_StartBlackAllocation_Lambda_391 {
    pub _empty: u8,
}

impl IncrementalMarking_StartBlackAllocation_Lambda_391 {
    #[inline]
    pub unsafe fn call(this: *const Self, local_heap: *mut LocalHeap) {
        if FlagValues::black_allocated_pages.to_bool() {
            // The freelists of the underlying spaces must anyway be empty after the
            // first call to FreeLinearAllocationAreasAndResetFreeLists(). However,
            // don't call FreeLinearAllocationAreas(), since it also frees the
            // shared-space areas.
            LocalHeap::FreeLinearAllocationAreasAndResetFreeLists(local_heap);
        } else {
            LocalHeap::MarkLinearAllocationAreasBlack(local_heap);
        }
    }
}

impl IncrementalMarking {
    pub unsafe fn FinishBlackAllocation(this: *mut Self) {
        if !(*this).black_allocation_ {
            return;
        }
        // Don't fixup the marking bitmaps of the black allocated pages, since the
        // concurrent marker may still be running and will access the page flags.
        (*this).black_allocation_ = false;
        Self::StopPointerTableBlackAllocation(this);
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Black allocation finished\n".as_ptr(),
                rt::va!(),
            );
        }
    }

    pub unsafe fn StartPointerTableBlackAllocation(this: *mut Self) {
        ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
            Heap::old_external_pointer_space(Self::heap(this))
                as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            true,
        );
        ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::set_allocate_black(
            Heap::cpp_heap_pointer_space(Self::heap(this))
                as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            true,
        );
        ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
            Heap::trusted_pointer_space(Self::heap(this)),
            true,
        );
        ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::set_allocate_black(
            Heap::js_dispatch_table_space(Self::heap(this)),
            true,
        );
        // Enable black allocation for shared spaces we own.
        if Isolate::owns_shareable_data(Self::isolate(this)) {
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
                Isolate::shared_external_pointer_space(Self::isolate(this))
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
                true,
            );
            ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
                Isolate::shared_trusted_pointer_space(Self::isolate(this)),
                true,
            );
        }
    }

    pub unsafe fn StopPointerTableBlackAllocation(this: *mut Self) {
        ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
            Heap::old_external_pointer_space(Self::heap(this))
                as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            false,
        );
        ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::set_allocate_black(
            Heap::cpp_heap_pointer_space(Self::heap(this))
                as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            false,
        );
        ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
            Heap::trusted_pointer_space(Self::heap(this)),
            false,
        );
        ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::set_allocate_black(
            Heap::js_dispatch_table_space(Self::heap(this)),
            false,
        );
        // Disable black allocation for shared spaces we own.
        if Isolate::owns_shareable_data(Self::isolate(this)) {
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::set_allocate_black(
                Isolate::shared_external_pointer_space(Self::isolate(this))
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
                false,
            );
            ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::set_allocate_black(
                Isolate::shared_trusted_pointer_space(Self::isolate(this)),
                false,
            );
        }
    }

    /// Returns the actual used time and actually marked bytes.
    pub unsafe fn CppHeapStep(
        this: *mut Self,
        max_duration: TimeDelta,
        marked_bytes_limit: __Cr_optional_15d95<usize>,
        step_origin: StepOrigin,
    ) -> pair<TimeDelta, usize> {
        let cpp_heap = CppHeap::From(Heap::cpp_heap((*this).heap_));
        if !HeapBase::incremental_marking_supported(cpp_heap as *const HeapBase) {
            return pair::<TimeDelta, usize>::new_5892();
        }
        let _gc_tracer_scope4 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer(Self::heap(this)),
            GCTracer_Scope::MC_INCREMENTAL_EMBEDDER_TRACING,
            thread_kind::kMain,
        ));
        let start = TimeTicks::Now();
        CppHeap::AdvanceMarking(
            cpp_heap,
            max_duration,
            marked_bytes_limit,
            if step_origin == step_origin::kTask {
                embedder_stack_state::kNoHeapPointers
            } else {
                embedder_stack_state::kMayContainHeapPointers
            },
        );
        pair::<TimeDelta, usize>::__Cr_new_T_T_155_a811d(
            TimeTicks::Now().base.op_sub_TimeTicks(start),
            CppHeap::last_bytes_marked(cpp_heap),
        )
    }

    /// Returns true if incremental marking was running and false otherwise.
    pub unsafe fn Stop(this: *mut Self) -> bool {
        if Self::IsStopped(this) {
            return false;
        }
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            let old_generation_size_mb = (Heap::OldGenerationSizeOfObjects(Self::heap(this)) / MB as usize) as i32;
            let old_generation_waste_mb = (Heap::OldGenerationWastedBytes(Self::heap(this)) / MB as usize) as i32;
            let old_generation_limit_mb =
                (HeapLimits::old_generation_allocation_limit(Heap::limits(Self::heap(this))) / MB as usize) as i32;
            Isolate::PrintWithTimestamp(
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
        if Self::IsMajorMarking(this) {
            HeapAllocator::RemoveAllocationObserver(
                Heap::allocator(Self::heap(this)),
                &raw mut (*this).old_generation_observer_ as *mut AllocationObserver,
                &raw mut (*this).new_generation_observer_ as *mut AllocationObserver,
            );
            (*this).major_collection_requested_via_stack_guard_ = false;
            StackGuard::ClearGC(Isolate::stack_guard(Self::isolate(this)));
        }
        (*this).marking_mode_ = marking_mode::kNoMarking;
        (*this).current_local_marking_worklists_ = std::ptr::null_mut::<MarkingWorklists_Local>();
        __Cr___optional_destruct_base_48189::<usize>::reset(
            &raw mut (*this).current_trace_id_.base.base.base.base.base.base,
        );
        Heap::SetIsMarkingFlag((*this).heap_, false);
        Heap::SetIsMinorMarkingFlag((*this).heap_, false);
        (*this).is_compacting_ = false;
        Self::FinishBlackAllocation(this);
        // Merge live bytes counters of background threads
        let mut begin_1 = unordered_map_MutablePage_ptr_55cf::begin(&raw mut (*this).background_live_bytes_);
        let end_1 = unordered_map_MutablePage_ptr_55cf::end(&raw mut (*this).background_live_bytes_);
        while !__Cr_op_eq_T_T_95895::<*mut MutablePage, isize>(begin_1, end_1) {
            let pair = begin_1.op_deref() as *const pair<*mut MutablePage, isize>;
            let memory_chunk = (*pair).first;
            let live_bytes = (*pair).second;
            if live_bytes != 0 {
                MutablePage::IncrementLiveBytesAtomically(memory_chunk, live_bytes);
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_013d>>::op_inc(&raw mut begin_1);
        }
        unordered_map_MutablePage_ptr_55cf::__Cr_clear_8a585(&raw mut (*this).background_live_bytes_);
        shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::reset(&raw mut (*this).schedule_);
        true
    }

    pub unsafe fn OldGenerationSizeOfObjects(this: *const Self) -> usize {
        // TODO(v8:14140): This is different to Heap::OldGenerationSizeOfObjects() in
        // that it only considers shared space for the shared space isolate. Consider
        // adjusting the Heap version.
        let is_shared_space_isolate = Isolate::is_shared_space_isolate(Heap::isolate((*this).heap_));
        let mut total: usize = 0;
        let mut spaces = PagedSpaceIterator::new((*this).heap_);
        let mut space = PagedSpaceIterator::Next(&raw mut spaces);
        while !space.is_null() {
            'next: {
                if BaseSpace::identity(space as *const BaseSpace) == SHARED_SPACE && !is_shared_space_isolate {
                    break 'next;
                }
                total = total.wrapping_add(Space::SizeOfObjects(space as *const Space));
            }
            space = PagedSpaceIterator::Next(&raw mut spaces);
        }
        total = total.wrapping_add({
            let this_1 = Heap::lo_space((*this).heap_) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_1)
        });
        total = total.wrapping_add({
            let this_2 = Heap::code_lo_space((*this).heap_) as *const LargeObjectSpace;
            LargeObjectSpace::SizeOfObjects(this_2)
        });
        if !Heap::shared_lo_space((*this).heap_).is_null() && is_shared_space_isolate {
            total = total.wrapping_add({
                let this_3 = Heap::shared_lo_space((*this).heap_) as *const LargeObjectSpace;
                LargeObjectSpace::SizeOfObjects(this_3)
            });
        }
        total
    }

    pub unsafe fn ShouldWaitForTask(this: *mut Self) -> bool {
        if !(*this).completion_task_scheduled_ {
            if Self::incremental_marking_job(this).is_null() {
                return false;
            }
            IncrementalMarkingJob::ScheduleTask(Self::incremental_marking_job(this));
            (*this).completion_task_scheduled_ = true;
            if !Self::TryInitializeTaskTimeout(this) {
                return false;
            }
        }
        let now = TimeTicks::Now();
        let wait_for_task = __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            now.base.op_cmp((*this).completion_task_timeout_.base),
            _CmpUnspecifiedParam { _empty: 0 },
        );
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Self::isolate(this),
                c"[IncrementalMarking] Completion: %s GC via stack guard, time left: %.1fms\n".as_ptr(),
                rt::va!(
                    if wait_for_task { c"Delaying".as_ptr() } else { c"Not delaying".as_ptr() },
                    TimeDelta::InMillisecondsF(&(*this).completion_task_timeout_.base.op_sub_TimeTicks(now))
                ),
            );
        }
        Heap::is_gc_tracing_category_enabled((*this).heap_);
        wait_for_task
    }

    pub unsafe fn TryInitializeTaskTimeout(this: *mut Self) -> bool {
        // Allowed overshoot percentage of incremental marking walltime.
        let kAllowedOvershootPercentBasedOnWalltime: f64 = 0.1;
        // Minimum overshoot in ms. This is used to allow moving away from stack
        // when marking was fast.
        let kMinAllowedOvershoot = TimeDelta { delta_: 50000 };
        let now = TimeTicks::Now();
        let allowed_overshoot = *max_TimeDelta(
            &raw const kMinAllowedOvershoot,
            &TimeDelta::FromMillisecondsD(
                TimeDelta::InMillisecondsF(&now.base.op_sub_TimeTicks((*this).start_time_))
                    * kAllowedOvershootPercentBasedOnWalltime,
            ),
        );
        let optional_avg_time_to_marking_task =
            IncrementalMarkingJob::AverageTimeToTask(Self::incremental_marking_job(this));
        // Only allowed to delay if the recorded average exists and is below the
        // threshold.
        let mut delaying = optional_avg_time_to_marking_task.base.base.base.base.base.__Cr_has_value_const_bef97()
            && __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                (*__Cr_optional_15d95::<TimeDelta>::__Cr_value_const_f94f7(
                    &raw const optional_avg_time_to_marking_task,
                ))
                .op_cmp(allowed_overshoot),
                _CmpUnspecifiedParam { _empty: 0 },
            );
        let optional_time_to_current_task =
            IncrementalMarkingJob::CurrentTimeToTask(Self::incremental_marking_job(this));
        // Don't bother delaying if the currently scheduled task is already waiting
        // too long.
        delaying = delaying
            && (!optional_time_to_current_task.base.base.base.base.base.__Cr_has_value_const_bef97()
                || __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                    (*__Cr_optional_15d95::<TimeDelta>::__Cr_value_const_f94f7(
                        &raw const optional_time_to_current_task,
                    ))
                    .op_cmp(allowed_overshoot),
                    _CmpUnspecifiedParam { _empty: 0 },
                ));
        if delaying {
            let delta: TimeDelta =
                if !optional_time_to_current_task.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    allowed_overshoot
                } else {
                    allowed_overshoot.op_sub(*__Cr_optional_15d95::<TimeDelta>::__Cr_value_const_f94f7(
                        &raw const optional_time_to_current_task,
                    ))
                };
            (*this).completion_task_timeout_ = now.base.time_internal_op_add_TimeDelta_const_e8bf3(delta);
        }
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            Isolate::PrintWithTimestamp(Self::isolate(this), c"[IncrementalMarking] Completion: %s GC via stack guard, avg time to task: %.1fms, current time to task: %.1fms allowed overshoot: %.1fms\n".as_ptr(), rt::va!(if delaying { c"Delaying".as_ptr() } else { c"Not delaying".as_ptr() }, if optional_avg_time_to_marking_task.base.base.base.base.base.__Cr_has_value_const_bef97() { TimeDelta::InMillisecondsF(__Cr_optional_15d95::<TimeDelta>::__Cr_op_arrow_const_0b061(&raw const optional_avg_time_to_marking_task)) } else { f32::NAN as f64 }, if optional_time_to_current_task.base.base.base.base.base.__Cr_has_value_const_bef97() { TimeDelta::InMillisecondsF(__Cr_optional_15d95::<TimeDelta>::__Cr_op_arrow_const_0b061(&raw const optional_time_to_current_task)) } else { f32::NAN as f64 }, TimeDelta::InMillisecondsF(&raw const allowed_overshoot)));
        }
        Heap::is_gc_tracing_category_enabled((*this).heap_);
        delaying
    }

    pub unsafe fn GetScheduledBytes(this: *mut Self, step_origin: StepOrigin) -> usize {
        Self::FetchBytesMarkedConcurrently(this);
        // TODO(v8:14140): Consider the size including young generation here as well
        // as the full marker marks both the young and old generations.
        let mut estimated_live_bytes = Self::OldGenerationSizeOfObjects(this);
        if (*v8_flags.p()).incremental_marking_unified_schedule.to_bool() {
            estimated_live_bytes =
                estimated_live_bytes.wrapping_add(CppHeap::used_size(CppHeap::From(Heap::cpp_heap((*this).heap_))));
        }
        let marked_bytes_limit = IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
            (*this).schedule_.op_arrow(),
            estimated_live_bytes,
        );
        if (*v8_flags.p()).trace_incremental_marking.to_bool() {
            let step_info = IncrementalMarkingSchedule::GetCurrentStepInfo((*this).schedule_.op_arrow());
            Isolate::PrintWithTimestamp(Self::isolate(this), c"[IncrementalMarking] Schedule: %zuKB to mark, origin: %s, elapsed: %.1f, marked: %zuKB (mutator: %zuKB, concurrent %zuKB), expected marked: %zuKB, estimated live: %zuKB, schedule delta: %+liKB\n".as_ptr(), rt::va!(marked_bytes_limit / KB as usize, ToString(step_origin), TimeDelta::InMillisecondsF(&raw const step_info.elapsed_time), IncrementalMarkingSchedule_StepInfo::marked_bytes(&raw const step_info) / KB as usize, step_info.mutator_marked_bytes / KB as usize, step_info.concurrent_marked_bytes / KB as usize, step_info.expected_marked_bytes / KB as usize, step_info.estimated_live_bytes / KB as usize, IncrementalMarkingSchedule_StepInfo::scheduled_delta_bytes(&raw const step_info) / KB as isize));
        }
        marked_bytes_limit
    }

    /// Performs incremental marking step and finalizes marking if complete.
    pub unsafe fn AdvanceAndFinalizeIfComplete(this: *mut Self) {
        let max_bytes_to_process = Self::GetScheduledBytes(this, step_origin::kTask);
        Self::Step(this, GetMaxDuration(step_origin::kTask), max_bytes_to_process, step_origin::kTask);
        if Self::IsMajorMarkingComplete(this) {
            Heap::FinalizeIncrementalMarkingAtomically(
                Self::heap(this),
                garbage_collection_reason::kFinalizeMarkingViaTask,
            );
        }
    }

    /// Performs incremental marking step and finalizes marking if the stack guard
    /// was already armed. If marking is complete but the stack guard wasn't armed
    /// yet, a finalization task is scheduled.
    pub unsafe fn AdvanceAndFinalizeIfNecessary(this: *mut Self) {
        if !Self::IsMajorMarking(this) {
            return;
        }
        Self::AdvanceOnAllocation(this);
        if (*this).major_collection_requested_via_stack_guard_ && Self::IsMajorMarkingComplete(this) {
            Heap::FinalizeIncrementalMarkingAtomically(
                Self::heap(this),
                garbage_collection_reason::kFinalizeMarkingViaStackGuard,
            );
        }
    }

    /// Performs incremental marking step for unit tests.
    pub unsafe fn AdvanceForTesting(this: *mut Self, max_duration: TimeDelta, max_bytes_to_mark: usize) {
        Self::Step(this, max_duration, max_bytes_to_mark, step_origin::kV8);
    }

    /// Performs incremental marking step and schedules job for finalization if
    /// marking completes.
    pub unsafe fn AdvanceOnAllocation(this: *mut Self) {
        let max_bytes_to_process = Self::GetScheduledBytes(this, step_origin::kV8);
        Self::Step(this, GetMaxDuration(step_origin::kV8), max_bytes_to_process, step_origin::kV8);
        // Bail out when an AlwaysAllocateScope is active as the assumption is that
        // there's no GC being triggered. Check this condition at last position to
        // allow a completion task to be scheduled.
        if Self::IsMajorMarkingComplete(this)
            && !Self::ShouldWaitForTask(this)
            && !Heap::always_allocate(Self::heap(this))
        {
            // When completion task isn't run soon enough, fall back to stack guard to
            // force completion.
            (*this).major_collection_requested_via_stack_guard_ = true;
            StackGuard::RequestGC(Isolate::stack_guard(Self::isolate(this)));
        }
    }

    pub unsafe fn ShouldFinalize(this: *const Self) -> bool {
        let cpp_heap = CppHeap::From(Heap::cpp_heap((*this).heap_)) as *const CppHeap;
        MarkingWorklists_Local::IsEmpty(MarkCompactCollector::local_marking_worklists(Heap::mark_compact_collector(
            Self::heap(this),
        ))) && CppHeap::ShouldFinalizeIncrementalMarking(cpp_heap)
    }

    /// Fetches marked byte counters from the concurrent marker.
    pub unsafe fn FetchBytesMarkedConcurrently(this: *mut Self) {
        if !(*v8_flags.p()).concurrent_marking.to_bool() {
            return;
        }
        let current_bytes_marked_concurrently =
            ConcurrentMarking::TotalMarkedBytes(Heap::concurrent_marking(Self::heap(this)));
        // The concurrent_marking()->TotalMarkedBytes() is not monotonic for a
        // short period of time when a concurrent marking task is finishing.
        if current_bytes_marked_concurrently > (*this).bytes_marked_concurrently_ {
            let delta = current_bytes_marked_concurrently.wrapping_sub((*this).bytes_marked_concurrently_);
            IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes((*this).schedule_.op_arrow(), delta);
            (*this).bytes_marked_concurrently_ = current_bytes_marked_concurrently;
        }
    }

    pub unsafe fn Step(
        this: *mut Self,
        max_duration: TimeDelta,
        mut marked_bytes_limit: usize,
        step_origin: StepOrigin,
    ) {
        rt::local!(incremental_marking_scope, NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            incremental_marking_scope,
            Counters::gc_incremental_marking(Isolate::counters(Self::isolate(this))),
            std::ptr::null_mut::<Isolate>(),
        );
        let _incremental_marking_scope = rt::guard(incremental_marking_scope);
        let _gc_tracer_scope5 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::MC_INCREMENTAL,
            thread_kind::kMain,
        ));
        let start = TimeTicks::Now();
        if (*v8_flags.p()).concurrent_marking.to_bool() {
            // It is safe to merge back all objects that were on hold to the shared
            // work list at Step because we are at a safepoint where all objects
            // are properly initialized. The exception is the last allocated object
            // before invoking an AllocationObserver. This allocation had no way to
            // escape and get marked though.
            MarkingWorklists_Local::MergeOnHold(Self::local_marking_worklists(this));
            MarkCompactCollector::MaybeEnableBackgroundThreadsInCycle(
                Heap::mark_compact_collector(Self::heap(this)),
                mark_compact_collector_call_origin::kIncrementalMarkingStep,
            );
        }
        if step_origin == step_origin::kTask {
            // We cannot publish the pending allocations for V8 step origin because the
            // last object was allocated before invoking the step.
            Heap::PublishMainThreadPendingAllocations(Self::heap(this));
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
        let mut cpp_heap_duration = TimeDelta::new();
        let mut cpp_heap_marked_bytes: usize = 0;
        let mut cpp_heap_marked_bytes_limit = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        if (*v8_flags.p()).incremental_marking_unified_schedule.to_bool() {
            __Cr_optional_15d95::<usize>::__Cr_emplace_T_467_7cb11(
                &raw mut cpp_heap_marked_bytes_limit,
                &raw mut marked_bytes_limit,
            );
        }
        let mut t_2 = Self::CppHeapStep(this, max_duration, cpp_heap_marked_bytes_limit, step_origin);
        tuple_TimeDelta_ref_usize_ref::op_assign_TimeDelta_usize_0(
            &mut tie_TimeDelta_usize(&raw mut cpp_heap_duration, &raw mut cpp_heap_marked_bytes),
            &raw mut t_2,
        );
        // Add an optional V8 step if we are not exceeding our limits.
        let mut v8_marked_bytes: usize = 0;
        let mut v8_time = TimeDelta::new();
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            cpp_heap_duration.op_cmp(max_duration),
            _CmpUnspecifiedParam { _empty: 0 },
        ) && (!(*v8_flags.p()).incremental_marking_unified_schedule.to_bool()
            || cpp_heap_marked_bytes < marked_bytes_limit)
        {
            let v8_start = TimeTicks::Now();
            let v8_marked_bytes_limit: usize = if (*v8_flags.p()).incremental_marking_unified_schedule.to_bool() {
                marked_bytes_limit.wrapping_sub(cpp_heap_marked_bytes)
            } else {
                marked_bytes_limit
            };
            let mut t_4 = MarkCompactCollector::ProcessMarkingWorklist_0(
                (*this).major_collector_,
                max_duration.op_sub(cpp_heap_duration),
                v8_marked_bytes_limit,
            );
            tuple_usize_ref___ignore_type_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_bf8c5(
                &mut tie_usize_ref___ignore_type_ref_1142(&raw mut v8_marked_bytes, ignore_.p()),
                &raw mut t_4,
            );
            v8_time = TimeTicks::Now().base.op_sub_TimeTicks(v8_start);
            GCTracer::AddIncrementalMarkingStep(
                Heap::tracer((*this).heap_),
                TimeDelta::InMillisecondsF(&raw const v8_time),
                v8_marked_bytes,
            );
        }
        if (*v8_flags.p()).concurrent_marking.to_bool() {
            MarkingWorklists_Local::ShareWork(Self::local_marking_worklists(this));
            ConcurrentMarking::RescheduleJobIfNeeded(
                Heap::concurrent_marking((*this).heap_),
                garbage_collector::MARK_COMPACTOR,
                task_priority::kUserVisible,
            );
        }
        if (*v8_flags.p()).trace_incremental_marking.to_bool()
            || Heap::is_gc_extra_tracing_category_enabled((*this).heap_)
        {
            let v8_max_duration = max_duration.op_sub(cpp_heap_duration);
            let v8_marked_bytes_limit: usize = if marked_bytes_limit > cpp_heap_marked_bytes {
                marked_bytes_limit.wrapping_sub(cpp_heap_marked_bytes)
            } else {
                0
            };
            let overall_duration = TimeTicks::Now().base.op_sub_TimeTicks(start);
            let marking_speed_in_bytes_per_ms =
                GCTracer::IncrementalMarkingSpeedInBytesPerMillisecond(Heap::tracer(Self::heap(this)));
            if (*v8_flags.p()).trace_incremental_marking.to_bool() {
                Isolate::PrintWithTimestamp(Self::isolate(this), c"[IncrementalMarking] Step: origin: %s overall: %.1fms V8: %zuKB (%zuKB), %.1fms (%.1fms), %.1fMB/s CppHeap: %zuKB (%zuKB), %.1fms (%.1fms)\n".as_ptr(), rt::va!(ToString(step_origin), TimeDelta::InMillisecondsF(&raw const overall_duration), v8_marked_bytes / KB as usize, v8_marked_bytes_limit / KB as usize, TimeDelta::InMillisecondsF(&raw const v8_time), TimeDelta::InMillisecondsF(&raw const v8_max_duration), marking_speed_in_bytes_per_ms * 1e03 / MB as f64, cpp_heap_marked_bytes / KB as usize, marked_bytes_limit / KB as usize, TimeDelta::InMillisecondsF(&raw const cpp_heap_duration), TimeDelta::InMillisecondsF(&raw const max_duration)));
            }
            Heap::is_gc_extra_tracing_category_enabled((*this).heap_);
        }
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap_) }
}

/// Describes in which context IncrementalMarking::Step() is used in. This
/// information is used when marking finishes and for marking progress
/// heuristics.
pub type StepOrigin = i32;
pub mod step_origin {
    /// The caller of Step() is not allowed to complete marking right away. A task
    /// is scheduled to complete the GC. When the task isn't
    /// run soon enough, the stack guard mechanism will be used.
    pub const kV8: i32 = 0;
    /// The caller of Step() will complete marking by running the GC right
    /// afterwards.
    pub const kTask: i32 = 1;
}

#[inline]
pub unsafe fn ToString(step_origin: StepOrigin) -> *const i8 {
    match step_origin {
        step_origin::kV8 => return c"V8".as_ptr(),
        step_origin::kTask => return c"task".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarking {
    pub heap_: *mut Heap,
    pub major_collector_: *mut MarkCompactCollector,
    pub minor_collector_: *mut MinorMarkSweepCollector,
    pub weak_objects_: *mut WeakObjects,
    pub current_local_marking_worklists_: *mut MarkingWorklists_Local,
    pub marking_state_: *mut MarkingState,
    pub start_time_: TimeTicks,
    pub main_thread_marked_bytes_: usize,
    /// A sample of concurrent_marking()->TotalMarkedBytes() at the last
    /// incremental marking step.
    pub bytes_marked_concurrently_: usize,
    pub marking_mode_: MarkingMode,
    pub is_compacting_: bool,
    pub black_allocation_: bool,
    pub completion_task_scheduled_: bool,
    pub completion_task_timeout_: TimeTicks,
    pub major_collection_requested_via_stack_guard_: bool,
    pub incremental_marking_job_: unique_ptr_IncrementalMarkingJob,
    pub new_generation_observer_: IncrementalMarking_Observer,
    pub old_generation_observer_: IncrementalMarking_Observer,
    pub background_live_bytes_mutex_: Mutex,
    pub background_live_bytes_: unordered_map_MutablePage_ptr_55cf,
    pub schedule_: shared_ptr<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>,
    pub current_trace_id_: __Cr_optional_15d95<usize>,
}

impl IncrementalMarking {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<IncrementalMarkingSchedule, *mut IncrementalMarkingSchedule>::dtor(&raw mut (*this).schedule_);
        unordered_map_MutablePage_ptr_55cf::__Cr_dtor_0fbf7(&raw mut (*this).background_live_bytes_);
        Mutex::dtor(&raw mut (*this).background_live_bytes_mutex_);
        IncrementalMarking_Observer::dtor(&raw mut (*this).old_generation_observer_);
        IncrementalMarking_Observer::dtor(&raw mut (*this).new_generation_observer_);
        unique_ptr_IncrementalMarkingJob::__Cr_dtor_b2cdf(&raw mut (*this).incremental_marking_job_);
    }

    #[inline]
    pub unsafe fn marking_mode(this: *const Self) -> MarkingMode { (*this).marking_mode_ }

    #[inline]
    pub unsafe fn IsMinorMarking(this: *const Self) -> bool { (*this).marking_mode_ == marking_mode::kMinorMarking }

    #[inline]
    pub unsafe fn IsMajorMarking(this: *const Self) -> bool { (*this).marking_mode_ == marking_mode::kMajorMarking }

    #[inline]
    pub unsafe fn IsStopped(this: *const Self) -> bool { !Self::IsMarking(this) }

    #[inline]
    pub unsafe fn IsMarking(this: *const Self) -> bool { (*this).marking_mode_ != marking_mode::kNoMarking }

    #[inline]
    pub unsafe fn IsMajorMarkingComplete(this: *const Self) -> bool {
        Self::IsMajorMarking(this) && Self::ShouldFinalize(this)
    }

    #[inline]
    pub unsafe fn MajorCollectionRequested(this: *const Self) -> bool {
        (*this).major_collection_requested_via_stack_guard_
    }

    #[inline]
    pub unsafe fn IsCompacting(this: *mut Self) -> bool { Self::IsMajorMarking(this) && (*this).is_compacting_ }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }

    #[inline]
    pub unsafe fn incremental_marking_job(this: *const Self) -> *mut IncrementalMarkingJob {
        (*this).incremental_marking_job_.get()
    }

    #[inline]
    pub unsafe fn black_allocation(this: *mut Self) -> bool { (*this).black_allocation_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarking_Observer {
    pub base: AllocationObserver,
    pub incremental_marking_: *mut IncrementalMarking,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarking_Observer_vtable {
    pub destroy: unsafe fn(*mut IncrementalMarking_Observer),
    pub delete: unsafe fn(*mut IncrementalMarking_Observer),
    pub Step: unsafe fn(*mut IncrementalMarking_Observer, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut IncrementalMarking_Observer) -> isize,
}

pub static IncrementalMarking_Observer_VTABLE: rt::Const<(rt::VTable<IncrementalMarking_Observer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncrementalMarking_Observer_vtable {
            destroy: IncrementalMarking_Observer::dtor,
            delete: |p0| unsafe {
                IncrementalMarking_Observer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: IncrementalMarking_Observer::Step,
            GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
        },
    },));

impl IncrementalMarking_Observer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }
}

impl IncrementalMarking {
    #[inline]
    pub unsafe fn marking_state(this: *mut Self) -> *mut MarkingState { (*this).marking_state_ }

    #[inline]
    pub unsafe fn local_marking_worklists(this: *const Self) -> *mut MarkingWorklists_Local {
        (*this).current_local_marking_worklists_
    }
}
