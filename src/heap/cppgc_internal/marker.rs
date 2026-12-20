// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marker.cc, src/heap/cppgc-internal/marker.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::heap_marking_type;
use crate::include::cppgc::heap_consistency::DisallowGarbageCollectionScope;
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentRegionBase};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::platform::{Platform, Platform_vtable};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::{
    JobDelegate, JobHandle_vtable, JobTask, Task, TaskPriority, TaskRunner, TaskRunner_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__memory::shared_ptr::shared_ptr_TaskRunner;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_636d1, __Cr_source_location___impl_value_b5fd0, source_location,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::base::logging::CmpEQImpl_MarkingType_MarkingType;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, make_unique_49c3, make_unique_dad0,
    unique_ptr_IncrementalMarkingSchedule, unique_ptr_JobHandle,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_5efe7, raw_hash_set_b627, raw_hash_set_b627_iterator,
};
use crate::src::heap::base::incremental_marking_schedule::IncrementalMarkingSchedule;
use crate::src::heap::base::stack::{Stack, StackVisitor};
use crate::src::heap::base::worklist::{
    Worklist_ConcurrentMarkingBailoutItem_64_Local, Worklist_EphemeronPairItem_64, Worklist_EphemeronPairItem_64_Local,
    Worklist_HeapObjectHeader_ptr_16_Local, Worklist_HeapObjectHeader_ptr_64_Local, Worklist_TraceDescriptor_512_Local,
    Worklist_WeakCallbackItem_16_Local, Worklist_WeakCallbackItem_64, Worklist_WeakCallbackItem_64_Local,
};
use crate::src::heap::cppgc_internal::compaction_worklists::CompactionWorklists;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::concurrent_marker::{ConcurrentMarker, ConcurrentMarkerBase};
use crate::src::heap::cppgc_internal::globals::kKB;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, HeapBase_vtable};
use crate::src::heap::cppgc_internal::heap_config::{MarkingConfig, collection_type};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, DrainWorklistWithPredicate_30_Lambda_Lambda_Local_Lambda, DynamicallyTraceMarkedObject_0,
    MarkingStateBase, MutatorMarkingState,
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_04321,
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_5fd42,
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_a495a,
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_c25a2,
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_f3f65,
};
use crate::src::heap::cppgc_internal::marking_visitor::{
    ConservativeMarkingVisitor, MutatorMarkingVisitor, RootMarkingVisitor,
};
use crate::src::heap::cppgc_internal::marking_worklists::{
    MarkingWorklists, MarkingWorklists_ConcurrentMarkingBailoutItem, MarkingWorklists_EphemeronPairItem,
    MarkingWorklists_ExternalMarkingWorklist, MarkingWorklists_WeakCallbackItem,
};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::process_heap::ProcessGlobalLock;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector, StatsCollector_AllocationObserver, StatsCollector_InternalScope_0_0,
    StatsCollector_InternalScope_0_1, StatsCollector_InternalScope_1_0,
};
use crate::src::heap::cppgc_internal::task_handle::{SingleThreadedHandle, SingleThreadedHandle_NonEmptyTag};
use crate::src::heap::cppgc_internal::visitor::ConservativeTracingVisitor;
use crate::src::heap::cppgc_internal::write_barrier::WriteBarrier_FlagUpdater;
use crate::src::heap::cppgc_js::cpp_heap::UnifiedHeapMarker;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_c5c4;

pub unsafe fn EnterIncrementalMarkingIfNeeded(config: MarkingConfig, heap: *mut HeapBase) -> bool {
    // Independent of the marking type, we arm the incremental bits. This allows
    // for other systems to push objects onto marking worklists for later
    // processing.
    WriteBarrier_FlagUpdater::Enter();
    HeapBase::set_incremental_marking_in_progress(heap, true);
    config.marking_type == heap_marking_type::kIncremental
        || config.marking_type == heap_marking_type::kIncrementalAndConcurrent
}

pub unsafe fn ExitIncrementalMarkingIfNeeded(config: MarkingConfig, heap: *mut HeapBase) -> bool {
    WriteBarrier_FlagUpdater::Exit();
    HeapBase::set_incremental_marking_in_progress(heap, false);
    config.marking_type == heap_marking_type::kIncremental
        || config.marking_type == heap_marking_type::kIncrementalAndConcurrent
}

pub unsafe fn DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut Worklist_ConcurrentMarkingBailoutItem_64_Local,
    callback: MarkerBase_ProcessWorklistsWithDeadline_Lambda_673,
) -> bool {
    DrainWorklistWithPredicate_30_Lambda_Lambda_Local_Lambda(
        DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_70 {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
        },
        DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_74 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut Worklist_EphemeronPairItem_64_Local,
    callback: MarkerBase_ProcessWorklistsWithDeadline_Lambda_743,
) -> bool {
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_a495a(
        DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_70 {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
        },
        DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_74 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut Worklist_TraceDescriptor_512_Local,
    callback: MarkerBase_ProcessWorklistsWithDeadline_Lambda_699,
) -> bool {
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_04321(
        DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_70 {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
        },
        DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_74 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut Worklist_HeapObjectHeader_ptr_16_Local,
    callback: MarkerBase_ProcessWorklistsWithDeadline_Lambda_687,
) -> bool {
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_5fd42(
        DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_70 {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
        },
        DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_74 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut Worklist_HeapObjectHeader_ptr_16_Local,
    callback: MarkerBase_ProcessWorklistsWithDeadline_Lambda_727,
) -> bool {
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_c25a2(
        DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_70 {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
        },
        DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_74 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda(
    stats_collector: *mut StatsCollector,
    marking_state: *mut BasicMarkingState,
    marked_bytes_deadline: usize,
    time_deadline: TimeTicks,
    worklist_local: *mut Worklist_HeapObjectHeader_ptr_64_Local,
    callback: MarkerBase_ProcessWorklistsWithDeadline_Lambda_714,
) -> bool {
    internal_DrainWorklistWithPredicate_150_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_f3f65(
        DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_70 {
            marking_state,
            marked_bytes_deadline,
            time_deadline,
        },
        DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_74 { stats_collector },
        worklist_local,
        callback,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_70 {
    pub marking_state: *mut BasicMarkingState,
    pub marked_bytes_deadline: usize,
    pub time_deadline: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_70 {
    pub marking_state: *mut BasicMarkingState,
    pub marked_bytes_deadline: usize,
    pub time_deadline: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_70 {
    pub marking_state: *mut BasicMarkingState,
    pub marked_bytes_deadline: usize,
    pub time_deadline: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_70 {
    pub marking_state: *mut BasicMarkingState,
    pub marked_bytes_deadline: usize,
    pub time_deadline: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_70 {
    pub marking_state: *mut BasicMarkingState,
    pub marked_bytes_deadline: usize,
    pub time_deadline: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_70 {
    pub marking_state: *mut BasicMarkingState,
    pub marked_bytes_deadline: usize,
    pub time_deadline: TimeTicks,
}

impl DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_70 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        (*this).marked_bytes_deadline <= BasicMarkingState::marked_bytes((*this).marking_state)
            || __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                {
                    let a_1 = TimeTicks::Now().base;
                    (*this).time_deadline.base.op_cmp(a_1)
                },
                _CmpUnspecifiedParam { _empty: 0 },
            )
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_70 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        (*this).marked_bytes_deadline <= BasicMarkingState::marked_bytes((*this).marking_state)
            || __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                {
                    let a_1 = TimeTicks::Now().base;
                    (*this).time_deadline.base.op_cmp(a_1)
                },
                _CmpUnspecifiedParam { _empty: 0 },
            )
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_70 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        (*this).marked_bytes_deadline <= BasicMarkingState::marked_bytes((*this).marking_state)
            || __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                {
                    let a_1 = TimeTicks::Now().base;
                    (*this).time_deadline.base.op_cmp(a_1)
                },
                _CmpUnspecifiedParam { _empty: 0 },
            )
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_70 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        (*this).marked_bytes_deadline <= BasicMarkingState::marked_bytes((*this).marking_state)
            || __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                {
                    let a_1 = TimeTicks::Now().base;
                    (*this).time_deadline.base.op_cmp(a_1)
                },
                _CmpUnspecifiedParam { _empty: 0 },
            )
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_70 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        (*this).marked_bytes_deadline <= BasicMarkingState::marked_bytes((*this).marking_state)
            || __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                {
                    let a_1 = TimeTicks::Now().base;
                    (*this).time_deadline.base.op_cmp(a_1)
                },
                _CmpUnspecifiedParam { _empty: 0 },
            )
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_70 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        (*this).marked_bytes_deadline <= BasicMarkingState::marked_bytes((*this).marking_state)
            || __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                {
                    let a_1 = TimeTicks::Now().base;
                    (*this).time_deadline.base.op_cmp(a_1)
                },
                _CmpUnspecifiedParam { _empty: 0 },
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_74 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_74 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_74 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_74 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_74 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_74 {
    pub stats_collector: *mut StatsCollector,
}

impl DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda_Lambda_74 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_0, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_0::new((*this).stats_collector, 17);
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda_Lambda_74 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_0, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_0::new((*this).stats_collector, 20);
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda_Lambda_74 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_0, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_0::new((*this).stats_collector, 18);
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda_Lambda_74 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_0, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_0::new((*this).stats_collector, 19);
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda_Lambda_74 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_0, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_0::new((*this).stats_collector, 16);
    }
}

impl DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda_Lambda_74 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_0, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_0::new((*this).stats_collector, 21);
    }
}

pub unsafe fn GetNextIncrementalStepDuration(schedule: *mut IncrementalMarkingSchedule, heap: *mut HeapBase) -> usize {
    IncrementalMarkingSchedule::GetNextIncrementalStepDuration(
        schedule,
        StatsCollector::allocated_object_size(HeapBase::stats_collector(heap)),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_IncrementalMarkingTask {
    pub base: Task,
    pub marker_: *mut MarkerBase,
    pub stack_state_: EmbedderStackState,
    // TODO(chromium:1056170): Change to CancelableTask.
    pub handle_: SingleThreadedHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_IncrementalMarkingTask_vtable {
    pub destroy: unsafe fn(*mut MarkerBase_IncrementalMarkingTask),
    pub delete: unsafe fn(*mut MarkerBase_IncrementalMarkingTask),
    pub Run: unsafe fn(*mut MarkerBase_IncrementalMarkingTask),
}

pub static MarkerBase_IncrementalMarkingTask_VTABLE: rt::Const<
    (rt::VTable<MarkerBase_IncrementalMarkingTask_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerBase_IncrementalMarkingTask_vtable {
        destroy: MarkerBase_IncrementalMarkingTask::dtor,
        delete: |p0| unsafe {
            MarkerBase_IncrementalMarkingTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: MarkerBase_IncrementalMarkingTask::Run,
    },
},));

impl MarkerBase_IncrementalMarkingTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SingleThreadedHandle::dtor(&raw mut (*this).handle_);
        Task::dtor(this as *mut Task);
    }

    pub unsafe fn ctor(this: *mut Self, marker: *mut MarkerBase, stack_state: EmbedderStackState) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const MarkerBase_IncrementalMarkingTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker_ = marker;
        (*this).stack_state_ = stack_state;
        (*this).handle_ = SingleThreadedHandle::new_NonEmptyTag(SingleThreadedHandle_NonEmptyTag { _empty: 0 });
    }

    // static
    pub unsafe fn Post(runner: *mut TaskRunner, marker: *mut MarkerBase) -> SingleThreadedHandle {
        let non_nestable_tasks_enabled: bool =
            ((**(runner as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(runner);
        let mut task = make_unique_dad0(
            marker,
            if non_nestable_tasks_enabled {
                embedder_stack_state::kNoHeapPointers
            } else {
                embedder_stack_state::kMayContainHeapPointers
            },
        );
        let _task = rt::guard(&raw mut task);
        let mut handle = SingleThreadedHandle::new_SingleThreadedHandle_ref((*task.op_arrow()).handle_);
        let _handle = rt::guard(&raw mut handle);
        if non_nestable_tasks_enabled {
            TaskRunner::PostNonNestableTask(
                runner,
                __Cr_unique_ptr_Task_abff1::new_30d8(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_636d1.p() }),
            );
        } else {
            TaskRunner::PostTask(
                runner,
                __Cr_unique_ptr_Task_abff1::new_30d8(&raw mut task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b5fd0.p() }),
            );
        }
        _handle.forget();
        handle
    }

    pub unsafe fn Run(this: *mut Self) {
        if (*this).handle_.IsCanceled() {
            return;
        }
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(MarkerBase::heap((*this).marker_)),
            StatsCollector::kIncrementalMark,
        ));
        if MarkerBase::IncrementalMarkingStep((*this).marker_, (*this).stack_state_) {
            // Incremental marking is done so should finalize GC.
            let this_1 = MarkerBase::heap((*this).marker_);
            ((**(this_1 as *const *const HeapBase_vtable)).FinalizeIncrementalGarbageCollectionIfNeeded)(
                this_1,
                (*this).stack_state_,
            );
        }
    }
}

impl MarkerBase {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform, config: MarkingConfig) {
        (*this).vptr = &raw const MarkerBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).config_ = config;
        (*this).platform_ = platform;
        (*this).foreground_task_runner_ = Platform::GetForegroundTaskRunner((*this).platform_);
        (*this).incremental_marking_handle_ = SingleThreadedHandle::new();
        MarkerBase_IncrementalMarkingAllocationObserver::ctor(
            &raw mut (*this).incremental_marking_allocation_observer_,
            this,
        );
        MarkingWorklists::ctor(&raw mut (*this).marking_worklists_);
        MutatorMarkingState::ctor(
            &raw mut (*this).mutator_marking_state_,
            heap,
            &raw mut (*this).marking_worklists_,
            Compactor::compaction_worklists(HeapBase::compactor(heap)),
        );
        (*this).last_bytes_marked_ = 0;
        (*this).is_marking_ = false;
        (*this).main_marking_disabled_for_testing_ = false;
        (*this).visited_cross_thread_persistents_in_atomic_pause_ = false;
        (*this).processed_cross_thread_weakness_ = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const MarkerBase_VTABLE.0.0.slots as *const rt::Table;
        // The fixed point iteration may have found not-fully-constructed objects.
        // Such objects should have already been found through the stack scan though
        // and should thus already be marked.
        if !MarkingWorklists_ExternalMarkingWorklist::IsEmpty_0(MarkingWorklists::not_fully_constructed_worklist(
            &raw mut (*this).marking_worklists_,
        )) {
            MarkingWorklists_ExternalMarkingWorklist::Clear_0(MarkingWorklists::not_fully_constructed_worklist(
                &raw mut (*this).marking_worklists_,
            ));
        }
        // |discovered_ephemeron_pairs_worklist_| may still hold ephemeron pairs with
        // dead keys.
        if !Worklist_EphemeronPairItem_64::IsEmpty(MarkingWorklists::discovered_ephemeron_pairs_worklist(
            &raw mut (*this).marking_worklists_,
        )) {
            Worklist_EphemeronPairItem_64::Clear(MarkingWorklists::discovered_ephemeron_pairs_worklist(
                &raw mut (*this).marking_worklists_,
            ));
        }
        MarkingWorklists_ExternalMarkingWorklist::Clear_0(MarkingWorklists::weak_containers_worklist(
            &raw mut (*this).marking_worklists_,
        ));
        MutatorMarkingState::dtor(&raw mut (*this).mutator_marking_state_);
        MarkingWorklists::dtor(&raw mut (*this).marking_worklists_);
        SingleThreadedHandle::dtor(&raw mut (*this).incremental_marking_handle_);
        shared_ptr_TaskRunner::dtor(&raw mut (*this).foreground_task_runner_);
    }
}

impl MarkerBase_IncrementalMarkingAllocationObserver {
    pub unsafe fn ctor(this: *mut Self, marker: *mut MarkerBase) {
        *(this as *mut StatsCollector_AllocationObserver) = StatsCollector_AllocationObserver::new();
        (*this).base.vptr =
            &raw const MarkerBase_IncrementalMarkingAllocationObserver_VTABLE.0.0.slots as *const rt::Table;
        (*this).marker_ = marker;
        (*this).current_allocated_size_ = 0;
    }

    pub unsafe fn AllocatedObjectSizeIncreased(this: *mut Self, delta: usize) {
        (*this).current_allocated_size_ = (*this).current_allocated_size_.wrapping_add(delta);
        if (*this).current_allocated_size_ > Self::kMinAllocatedBytesPerStep {
            MarkerBase::AdvanceMarkingOnAllocation((*this).marker_);
            (*this).current_allocated_size_ = 0;
        }
    }
}

impl MarkerBase {
    pub unsafe fn StartMarking(this: *mut Self) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            if (*this).config_.marking_type == heap_marking_type::kAtomic {
                StatsCollector::kAtomicMark
            } else {
                StatsCollector::kIncrementalMark
            },
        ));
        StatsCollector::NotifyMarkingStarted(
            HeapBase::stats_collector(Self::heap(this)),
            (*this).config_.collection_type,
            (*this).config_.marking_type,
            (*this).config_.is_forced_gc,
        );
        (*this).is_marking_ = true;
        if EnterIncrementalMarkingIfNeeded((*this).config_, Self::heap(this)) {
            let _inner_stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kMarkIncrementalStart,
            ));
            // Performing incremental or concurrent marking.
            IncrementalMarkingSchedule::NotifyIncrementalMarkingStart(
                ((**(this as *const *const MarkerBase_vtable)).schedule)(this)
            );
            // Scanning the stack is expensive so we only do it at the atomic pause.
            Self::VisitLocalRoots(this, embedder_stack_state::kNoHeapPointers);
            ((**(this as *const *const MarkerBase_vtable)).ScheduleIncrementalMarkingTask)(this);
            if (*this).config_.marking_type == heap_marking_type::kIncrementalAndConcurrent {
                MutatorMarkingState::Publish(&raw mut (*this).mutator_marking_state_);
                ConcurrentMarkerBase::Start(((**(this as *const *const MarkerBase_vtable)).concurrent_marker)(this));
            }
            Self::MarkStrongCrossThreadRoots(this);
            StatsCollector::RegisterObserver(
                HeapBase::stats_collector(Self::heap(this)),
                &raw mut (*this).incremental_marking_allocation_observer_ as *mut StatsCollector_AllocationObserver,
            );
        }
    }

    pub unsafe fn HandleNotFullyConstructedObjects(this: *mut Self) {
        if (*this).config_.stack_state == embedder_stack_state::kNoHeapPointers {
            MutatorMarkingState::FlushNotFullyConstructedObjects(&raw mut (*this).mutator_marking_state_);
        } else {
            Self::MarkNotFullyConstructedObjects(this);
        }
    }

    pub unsafe fn EnterAtomicPause(this: *mut Self, stack_state: EmbedderStackState) {
        let _top_stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kAtomicMark,
        ));
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kMarkAtomicPrologue,
        ));
        let old_marking_type = (*this).config_.marking_type;
        if ExitIncrementalMarkingIfNeeded((*this).config_, Self::heap(this)) {
            // Cancel remaining incremental tasks. Concurrent marking jobs are left to
            // run in parallel with the atomic pause until the mutator thread runs out
            // of work.
            SingleThreadedHandle::CancelIfNonEmpty(&raw mut (*this).incremental_marking_handle_);
            StatsCollector::UnregisterObserver(
                HeapBase::stats_collector(Self::heap(this)),
                &raw mut (*this).incremental_marking_allocation_observer_ as *mut StatsCollector_AllocationObserver,
            );
        }
        (*this).config_.stack_state = stack_state;
        (*this).config_.marking_type = heap_marking_type::kAtomic;
        BasicMarkingState::set_in_atomic_pause(&raw mut (*this).mutator_marking_state_.base);
        // VisitLocalRoots() also resets the LABs.
        Self::VisitLocalRoots(this, (*this).config_.stack_state);
        // Early marking of strong cross-thread roots before parallel marking. Helps
        // avoiding long single-threaded marking phases.
        Self::MarkStrongCrossThreadRoots(this);
        Self::HandleNotFullyConstructedObjects(this);
        if old_marking_type == heap_marking_type::kIncrementalAndConcurrent {
            // Start parallel marking.
            MutatorMarkingState::Publish(&raw mut (*this).mutator_marking_state_);
            let marker: *mut ConcurrentMarkerBase =
                ((**(this as *const *const MarkerBase_vtable)).concurrent_marker)(this);
            if ConcurrentMarkerBase::IsActive(marker) {
                ConcurrentMarkerBase::NotifyIncrementalMutatorStepCompleted(marker);
            } else {
                ConcurrentMarkerBase::Start(marker);
            }
        }
    }

    pub unsafe fn ReEnableConcurrentMarking(this: *mut Self) {
        rt::check!((*this).is_marking_, V8_Fatal, c"is_marking_");
        if (*this).config_.marking_type == heap_marking_type::kAtomic {
            return;
        }
        let _cmp = CmpEQImpl_MarkingType_MarkingType((*this).config_.marking_type, heap_marking_type::kIncremental);
        rt::check!(_cmp, V8_Fatal, c"config_.marking_type == MarkingConfig::MarkingType::kIncremental");
        (*this).config_.marking_type = heap_marking_type::kIncrementalAndConcurrent;
        MutatorMarkingState::Publish(&raw mut (*this).mutator_marking_state_);
        let marker: *mut ConcurrentMarkerBase = ((**(this as *const *const MarkerBase_vtable)).concurrent_marker)(this);
        rt::check!(!ConcurrentMarkerBase::IsActive(marker), V8_Fatal, c"!marker.IsActive()");
        ConcurrentMarkerBase::Start(marker);
        rt::check!(ConcurrentMarkerBase::IsActive(marker), V8_Fatal, c"marker.IsActive()");
    }

    pub unsafe fn LeaveAtomicPause(this: *mut Self) {
        {
            let _top_stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kAtomicMark,
            ));
            let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kMarkAtomicEpilogue,
            ));
            let overall_marked_bytes: usize = BasicMarkingState::marked_bytes(
                &raw const (*this).mutator_marking_state_.base,
            )
            .wrapping_add(ConcurrentMarkerBase::concurrently_marked_bytes(((**(this
                as *const *const MarkerBase_vtable))
                .concurrent_marker)(this)));
            StatsCollector::NotifyMarkingCompleted(HeapBase::stats_collector(Self::heap(this)), overall_marked_bytes);
            (*this).is_marking_ = false;
        }
        Self::ProcessWeakness(this);
        HeapBase::SetStackStateOfPrevGC(Self::heap(this), (*this).config_.stack_state);
    }

    pub unsafe fn EnterProcessGlobalAtomicPause(this: *mut Self) { Self::VisitCrossThreadRoots(this); }

    pub unsafe fn FinishMarking(this: *mut Self, stack_state: EmbedderStackState) {
        Self::EnterAtomicPause(this, stack_state);
        Self::EnterProcessGlobalAtomicPause(this);
        {
            let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kAtomicMark,
            ));
            rt::check!(
                Self::AdvanceMarkingWithLimits(this, TimeDelta::Max(), usize::MAX),
                V8_Fatal,
                c"AdvanceMarkingWithLimits(v8::base::TimeDelta::Max(), SIZE_MAX)"
            );
            if Self::JoinConcurrentMarkingIfNeeded(this) {
                rt::check!(
                    Self::AdvanceMarkingWithLimits(this, TimeDelta::Max(), usize::MAX),
                    V8_Fatal,
                    c"AdvanceMarkingWithLimits(v8::base::TimeDelta::Max(), SIZE_MAX)"
                );
            }
            MutatorMarkingState::Publish(&raw mut (*this).mutator_marking_state_);
        }
        Self::LeaveAtomicPause(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackJobTask {
    pub base: JobTask,
    pub marker_: *mut MarkerBase,
    pub callback_worklist_: *mut Worklist_WeakCallbackItem_64,
    pub broker_: *mut LivenessBroker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackJobTask_vtable {
    pub destroy: unsafe fn(*mut WeakCallbackJobTask),
    pub delete: unsafe fn(*mut WeakCallbackJobTask),
    pub Run: unsafe fn(*mut WeakCallbackJobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const WeakCallbackJobTask, usize) -> usize,
}

pub static WeakCallbackJobTask_VTABLE: rt::Const<(rt::VTable<WeakCallbackJobTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCallbackJobTask_vtable {
            destroy: WeakCallbackJobTask::dtor,
            delete: |p0| unsafe {
                WeakCallbackJobTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: WeakCallbackJobTask::Run,
            GetMaxConcurrency: WeakCallbackJobTask::GetMaxConcurrency,
        },
    },));

impl WeakCallbackJobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    #[inline]
    pub unsafe fn new(
        marker: *mut MarkerBase,
        callback_worklist: *mut Worklist_WeakCallbackItem_64,
        broker: *mut LivenessBroker,
    ) -> Self {
        let mut this =
            Self { base: JobTask::new(), marker_: marker, callback_worklist_: callback_worklist, broker_: broker };
        this.base.vptr = &raw const WeakCallbackJobTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_1::new(
            HeapBase::stats_collector(MarkerBase::heap((*this).marker_)),
            StatsCollector::kConcurrentWeakCallback,
        ));
        let mut local = Worklist_WeakCallbackItem_64_Local::new((*this).callback_worklist_);
        let _local = rt::guard(&raw mut local);
        let mut item = rt::room!(MarkingWorklists_WeakCallbackItem);
        while Worklist_WeakCallbackItem_64_Local::Pop(&raw mut local, &raw mut item) {
            rt::known(item.callback)((*this).broker_, item.parameter);
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        Worklist_WeakCallbackItem_64::Size((*this).callback_worklist_).wrapping_add(worker_count).min(1)
    }
}

impl MarkerBase {
    pub unsafe fn ProcessCrossThreadWeaknessIfNeeded(this: *mut Self) {
        if (*this).processed_cross_thread_weakness_ {
            return;
        }
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kAtomicWeak,
        ));
        // Weakness callbacks are forbidden from allocating objects.
        let mut disallow_gc_scope = rt::room!(DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(&raw mut disallow_gc_scope, &raw mut (*(*this).heap_).base_HeapHandle);
        let _disallow_gc_scope = rt::guard(&raw mut disallow_gc_scope);
        let mut root_marking_visitor = rt::room!(RootMarkingVisitor);
        RootMarkingVisitor::ctor(&raw mut root_marking_visitor, &raw mut (*this).mutator_marking_state_);
        // Processing cross-thread roots requires taking the global process lock.
        // Process these weak roots first to minimize the time the lock is held.
        ProcessGlobalLock::AssertHeld();
        rt::check!(
            (*this).visited_cross_thread_persistents_in_atomic_pause_,
            V8_Fatal,
            c"visited_cross_thread_persistents_in_atomic_pause_"
        );
        CrossThreadPersistentRegion::Iterate(
            HeapBase::GetWeakCrossThreadPersistentRegion(Self::heap(this)),
            &raw mut root_marking_visitor.base.base,
        );
        ProcessGlobalLock::Unlock_0();
        (*this).processed_cross_thread_weakness_ = true;
    }

    pub unsafe fn ProcessWeakness(this: *mut Self) {
        Self::ProcessCrossThreadWeaknessIfNeeded(this);
        // Weakness callbacks are forbidden from allocating objects.
        let mut disallow_gc_scope = rt::room!(DisallowGarbageCollectionScope);
        DisallowGarbageCollectionScope::ctor(&raw mut disallow_gc_scope, &raw mut (*(*this).heap_).base_HeapHandle);
        let _disallow_gc_scope = rt::guard(&raw mut disallow_gc_scope);
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kAtomicWeak,
        ));
        let mut root_marking_visitor = rt::room!(RootMarkingVisitor);
        RootMarkingVisitor::ctor(&raw mut root_marking_visitor, &raw mut (*this).mutator_marking_state_);
        // Launch the parallel job before anything else to provide the maximum time
        // slice for processing.
        let mut broker = LivenessBrokerFactory::Create();
        let mut job_handle =
            unique_ptr_JobHandle::new_default_delete_JobHandle_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        let _job_handle = rt::guard(&raw mut job_handle);
        if HeapBase::marking_support(Self::heap(this)) == heap_marking_type::kIncrementalAndConcurrent {
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut job_handle,
                &mut rt::scoped(((**((*this).platform_ as *const *const Platform_vtable)).PostJob)(
                    (*this).platform_,
                    task_priority::kUserBlocking,
                    rt::same_bytes(__Cr_unique_ptr_JobTask_1a2db::new_60de(
                        &mut rt::scoped(make_unique_49c3(
                            this,
                            MarkingWorklists::parallel_weak_callback_worklist(&raw mut (*this).marking_worklists_),
                            &raw mut broker,
                        ))
                        .0,
                    )),
                ))
                .0,
            );
        }
        // Process same-thread roots.
        PersistentRegionBase::Iterate(
            HeapBase::GetWeakPersistentRegion(Self::heap(this)) as *mut PersistentRegionBase,
            &raw mut root_marking_visitor.base.base,
        );
        if HeapBase::generational_gc_supported(Self::heap(this)) {
            let remembered_set: *mut OldToNewRememberedSet = HeapBase::remembered_set(Self::heap(this));
            if (*this).config_.collection_type == collection_type::kMinor {
                // Custom callbacks assume that untraced pointers point to not yet freed
                // objects. They must make sure that upon callback completion no
                // UntracedMember points to a freed object. This may not hold true if a
                // custom callback for an old object operates with a reference to a young
                // object that was freed on a minor collection cycle. To maintain the
                // invariant that UntracedMembers always point to valid objects, execute
                // custom callbacks for old objects on each minor collection cycle.
                OldToNewRememberedSet::ExecuteCustomCallbacks(remembered_set, broker);
            } else {
                // For major GCs, just release all the remembered weak callbacks.
                OldToNewRememberedSet::ReleaseCustomCallbacks(remembered_set);
            }
        }
        {
            // First, process weak container callbacks.
            let _inner_stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kWeakContainerCallbacksProcessing,
            ));
            let mut item = rt::room!(MarkingWorklists_WeakCallbackItem);
            let collections_local: *mut Worklist_WeakCallbackItem_64_Local =
                BasicMarkingState::weak_container_callback_worklist(&raw mut (*this).mutator_marking_state_.base);
            while Worklist_WeakCallbackItem_64_Local::Pop(collections_local, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
            }
        }
        {
            // Then, process custom weak callbacks.
            let _inner_stats_scope_2 = rt::scoped(StatsCollector_InternalScope_0_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kCustomCallbacksProcessing,
            ));
            let mut item = rt::room!(MarkingWorklists_WeakCallbackItem);
            let custom_callbacks: *mut Worklist_WeakCallbackItem_16_Local =
                BasicMarkingState::weak_custom_callback_worklist(&raw mut (*this).mutator_marking_state_.base);
            while Worklist_WeakCallbackItem_16_Local::Pop(custom_callbacks, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
                if HeapBase::generational_gc_supported(Self::heap(this)) {
                    OldToNewRememberedSet::AddWeakCallback(HeapBase::remembered_set(Self::heap(this)), item);
                }
            }
        }
        if job_handle.to_bool() {
            let this_1 = job_handle.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        } else {
            let mut item = rt::room!(MarkingWorklists_WeakCallbackItem);
            let local: *mut Worklist_WeakCallbackItem_64_Local =
                BasicMarkingState::parallel_weak_callback_worklist(&raw mut (*this).mutator_marking_state_.base);
            while Worklist_WeakCallbackItem_64_Local::Pop(local, &raw mut item) {
                rt::known(item.callback)(&raw const broker, item.parameter);
            }
        }
    }

    pub unsafe fn VisitLocalRoots(this: *mut Self, stack_state: EmbedderStackState) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kMarkVisitRoots,
        ));
        // Reset LABs before scanning roots. LABs are cleared to allow
        // ObjectStartBitmap handling without considering LABs.
        ObjectAllocator::ResetLinearAllocationBuffers(HeapBase::object_allocator(Self::heap(this)));
        {
            let _inner_stats_scope = rt::scoped(StatsCollector_InternalScope_1_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kMarkVisitPersistents,
            ));
            let mut root_marking_visitor = rt::room!(RootMarkingVisitor);
            RootMarkingVisitor::ctor(&raw mut root_marking_visitor, &raw mut (*this).mutator_marking_state_);
            PersistentRegionBase::Iterate(
                HeapBase::GetStrongPersistentRegion(Self::heap(this)) as *mut PersistentRegionBase,
                &raw mut root_marking_visitor.base.base,
            );
        }
        if stack_state != embedder_stack_state::kNoHeapPointers {
            let _stack_stats_scope = rt::scoped(StatsCollector_InternalScope_1_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kMarkVisitStack,
            ));
            let this_1 = Self::heap(this);
            Stack::base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_a9e46(
                ((**(this_1 as *const *const HeapBase_vtable)).stack)(this_1),
                MarkerBase_VisitLocalRoots_Lambda { this_: this },
            );
        }
        if (*this).config_.collection_type == collection_type::kMinor {
            let _inner_stats_scope_2 = rt::scoped(StatsCollector_InternalScope_0_0::new(
                HeapBase::stats_collector(Self::heap(this)),
                StatsCollector::kMarkVisitRememberedSets,
            ));
            OldToNewRememberedSet::Visit(
                HeapBase::remembered_set(Self::heap(this)),
                ((**(this as *const *const MarkerBase_vtable)).visitor)(this),
                ((**(this as *const *const MarkerBase_vtable)).conservative_visitor)(this),
                &raw mut (*this).mutator_marking_state_,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_VisitLocalRoots_Lambda {
    pub this_: *mut MarkerBase,
}

impl MarkerBase_VisitLocalRoots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let this_1 = MarkerBase::heap((*this).this_);
        Stack::IteratePointersUntilMarker(
            ((**(this_1 as *const *const HeapBase_vtable)).stack)(this_1),
            ((**((*this).this_ as *const *const MarkerBase_vtable)).stack_visitor)((*this).this_),
        );
    }
}

impl MarkerBase {
    pub unsafe fn VisitCrossThreadRoots(this: *mut Self) {
        let _inner_stats_scope = rt::scoped(StatsCollector_InternalScope_1_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kMarkVisitCrossThreadPersistents,
        ));
        let _cmp = CmpEQImpl_MarkingType_MarkingType((*this).config_.marking_type, heap_marking_type::kAtomic);
        rt::check!(_cmp, V8_Fatal, c"config_.marking_type == MarkingConfig::MarkingType::kAtomic");
        rt::check!(
            !(*this).visited_cross_thread_persistents_in_atomic_pause_,
            V8_Fatal,
            c"!visited_cross_thread_persistents_in_atomic_pause_"
        );
        // Lock guards against changes to {Weak}CrossThreadPersistent handles, that
        // may conflict with marking. E.g., a WeakCrossThreadPersistent may be
        // converted into a CrossThreadPersistent which requires that the handle
        // is either cleared or the object is retained.
        ProcessGlobalLock::Lock_0();
        let mut root_marking_visitor = rt::room!(RootMarkingVisitor);
        RootMarkingVisitor::ctor(&raw mut root_marking_visitor, &raw mut (*this).mutator_marking_state_);
        CrossThreadPersistentRegion::Iterate(
            HeapBase::GetStrongCrossThreadPersistentRegion(Self::heap(this)),
            &raw mut root_marking_visitor.base.base,
        );
        (*this).visited_cross_thread_persistents_in_atomic_pause_ = true;
    }

    pub unsafe fn MarkStrongCrossThreadRoots(this: *mut Self) {
        ProcessGlobalLock::Lock_0();
        let mut root_marking_visitor = rt::room!(RootMarkingVisitor);
        RootMarkingVisitor::ctor(&raw mut root_marking_visitor, &raw mut (*this).mutator_marking_state_);
        CrossThreadPersistentRegion::Iterate(
            HeapBase::GetStrongCrossThreadPersistentRegion(Self::heap(this)),
            &raw mut root_marking_visitor.base.base,
        );
        ProcessGlobalLock::Unlock_0();
    }

    pub unsafe fn ScheduleIncrementalMarkingTask(this: *mut Self) {
        if !(*this).foreground_task_runner_.to_bool() || (*this).incremental_marking_handle_.to_bool() {
            return;
        }
        SingleThreadedHandle::op_assign(
            &raw mut (*this).incremental_marking_handle_,
            &mut rt::scoped(MarkerBase_IncrementalMarkingTask::Post((*this).foreground_task_runner_.get(), this)).0,
        );
    }

    pub unsafe fn IncrementalMarkingStepForTesting(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        Self::IncrementalMarkingStep(this, stack_state)
    }

    pub unsafe fn IncrementalMarkingStep(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        if stack_state == embedder_stack_state::kNoHeapPointers {
            MutatorMarkingState::FlushNotFullyConstructedObjects(&raw mut (*this).mutator_marking_state_);
        }
        (*this).config_.stack_state = stack_state;
        let marked_bytes_limit = GetNextIncrementalStepDuration(
            ((**(this as *const *const MarkerBase_vtable)).schedule)(this),
            (*this).heap_,
        );
        Self::AdvanceMarkingWithLimits(this, Self::kMaximumIncrementalStepDuration, marked_bytes_limit)
    }

    pub unsafe fn AdvanceMarkingOnAllocation(this: *mut Self) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kIncrementalMark,
        ));
        let _nested_scope = rt::scoped(StatsCollector_InternalScope_0_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kMarkOnAllocation,
        ));
        ((**(this as *const *const MarkerBase_vtable)).AdvanceMarkingOnAllocationImpl)(this);
    }

    pub unsafe fn AdvanceMarkingOnAllocationImpl(this: *mut Self) {
        let marked_bytes_limit = GetNextIncrementalStepDuration(
            ((**(this as *const *const MarkerBase_vtable)).schedule)(this),
            (*this).heap_,
        );
        if Self::AdvanceMarkingWithLimits(this, Self::kMaximumIncrementalStepDuration, marked_bytes_limit) {
            // Schedule another incremental task for finalizing without a stack.
            ((**(this as *const *const MarkerBase_vtable)).ScheduleIncrementalMarkingTask)(this);
        }
    }

    pub unsafe fn JoinConcurrentMarkingIfNeeded(this: *mut Self) -> bool {
        if (*this).config_.marking_type != heap_marking_type::kAtomic
            || !ConcurrentMarkerBase::Join(((**(this as *const *const MarkerBase_vtable)).concurrent_marker)(this))
        {
            return false;
        }
        // Concurrent markers may have pushed some "leftover" in-construction objects
        // after flushing in EnterAtomicPause.
        Self::HandleNotFullyConstructedObjects(this);
        true
    }

    pub unsafe fn NotifyConcurrentMarkingOfWorkIfNeeded(this: *mut Self, priority: TaskPriority) {
        let marker: *mut ConcurrentMarkerBase = ((**(this as *const *const MarkerBase_vtable)).concurrent_marker)(this);
        if ConcurrentMarkerBase::IsActive(marker) {
            ConcurrentMarkerBase::NotifyOfWorkIfNeeded(marker, priority);
        }
    }

    pub unsafe fn AdvanceMarkingWithLimitsEpilogue(this: *mut Self) {
        ((**(this as *const *const MarkerBase_vtable)).ScheduleIncrementalMarkingTask)(this);
        if (*this).config_.marking_type == heap_marking_type::kIncrementalAndConcurrent {
            ConcurrentMarkerBase::NotifyIncrementalMutatorStepCompleted(((**(this
                as *const *const MarkerBase_vtable))
                .concurrent_marker)(this));
        }
    }

    pub unsafe fn AdvanceMarkingWithLimits(
        this: *mut Self,
        max_duration: TimeDelta,
        marked_bytes_limit: usize,
    ) -> bool {
        if (*this).main_marking_disabled_for_testing_ {
            Self::AdvanceMarkingWithLimitsEpilogue(this);
            return false;
        }
        let _deadline_scope = rt::scoped(StatsCollector_InternalScope_0_0::new_const_i8_ptr_f64_679e(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kMarkTransitiveClosureWithDeadline,
            c"max_duration_ms".as_ptr(),
            TimeDelta::InMillisecondsF(&raw const max_duration),
            c"max_bytes".as_ptr(),
            marked_bytes_limit,
        ));
        (*this).last_bytes_marked_ = 0;
        let time_deadline: TimeTicks = TimeTicks::Now().base.op_add(max_duration);
        // `ProcessWorklistsWithDeadline()` below checks against `marked_bytes()`
        // which are never reset.
        let mut marked_bytes_deadline: usize = marked_bytes_limit
            .wrapping_add(BasicMarkingState::marked_bytes(&raw const (*this).mutator_marking_state_.base));
        if marked_bytes_deadline < marked_bytes_limit {
            marked_bytes_deadline = usize::MAX;
        }
        let is_done = Self::ProcessWorklistsWithDeadline(this, time_deadline, marked_bytes_deadline);
        (*this).last_bytes_marked_ =
            BasicMarkingState::RecentlyMarkedBytes(&raw mut (*this).mutator_marking_state_.base);
        IncrementalMarkingSchedule::AddMutatorThreadMarkedBytes(
            ((**(this as *const *const MarkerBase_vtable)).schedule)(this),
            (*this).last_bytes_marked_,
        );
        MutatorMarkingState::Publish(&raw mut (*this).mutator_marking_state_);
        if !is_done {
            Self::AdvanceMarkingWithLimitsEpilogue(this);
        }
        is_done
    }

    pub unsafe fn ProcessWorklistsWithDeadline(
        this: *mut Self,
        time_deadline: TimeTicks,
        marked_bytes_deadline: usize,
    ) -> bool {
        let stats_collector = HeapBase::stats_collector(Self::heap(this));
        let _stats_scope =
            rt::scoped(StatsCollector_InternalScope_0_0::new(stats_collector, StatsCollector::kMarkTransitiveClosure));
        let mut saved_did_discover_new_ephemeron_pairs = false;
        loop {
            BasicMarkingState::ResetDidDiscoverNewEphemeronPairs(&raw mut (*this).mutator_marking_state_.base);
            if (*this).config_.marking_type == heap_marking_type::kAtomic
                || IncrementalMarkingSchedule::ShouldFlushEphemeronPairs(((**(this
                    as *const *const MarkerBase_vtable))
                    .schedule)(this))
            {
                MutatorMarkingState::FlushDiscoveredEphemeronPairs(&raw mut (*this).mutator_marking_state_);
            }
            // Bailout objects may be complicated to trace and thus might take longer
            // than other objects. Therefore we reduce the interval between deadline
            // checks to guarantee the deadline is not exceeded. This block also ignores
            // `marked_bytes_deadline` and instead forces marking of bailout objects
            // independent of the actual schedule. We only respect time deadlines here.
            if !DrainWorklistWithBytesAndTimeDeadline_16_30_Local_Lambda(
                stats_collector,
                &raw mut (*this).mutator_marking_state_.base,
                MarkerBase_ProcessWorklistsWithDeadline_marked_bytes_deadline_for_bailout_objects,
                time_deadline,
                BasicMarkingState::concurrent_marking_bailout_worklist(&raw mut (*this).mutator_marking_state_.base),
                MarkerBase_ProcessWorklistsWithDeadline_Lambda_673 { this_: this },
            ) {
                return false;
            }
            if !DrainWorklistWithBytesAndTimeDeadline_20_150_Local_Lambda(
                stats_collector,
                &raw mut (*this).mutator_marking_state_.base,
                marked_bytes_deadline,
                time_deadline,
                BasicMarkingState::previously_not_fully_constructed_worklist(
                    &raw mut (*this).mutator_marking_state_.base,
                ),
                MarkerBase_ProcessWorklistsWithDeadline_Lambda_687 { this_: this },
            ) {
                return false;
            }
            if !DrainWorklistWithBytesAndTimeDeadline_17_150_Local_Lambda(
                stats_collector,
                &raw mut (*this).mutator_marking_state_.base,
                marked_bytes_deadline,
                time_deadline,
                MarkingStateBase::marking_worklist(&raw mut (*this).mutator_marking_state_.base.base),
                MarkerBase_ProcessWorklistsWithDeadline_Lambda_699 { this_: this },
            ) {
                return false;
            }
            if !DrainWorklistWithBytesAndTimeDeadline_19_150_Local_Lambda(
                stats_collector,
                &raw mut (*this).mutator_marking_state_.base,
                marked_bytes_deadline,
                time_deadline,
                BasicMarkingState::write_barrier_worklist(&raw mut (*this).mutator_marking_state_.base),
                MarkerBase_ProcessWorklistsWithDeadline_Lambda_714 { this_: this },
            ) {
                return false;
            }
            if !DrainWorklistWithBytesAndTimeDeadline_18_150_Local_Lambda(
                stats_collector,
                &raw mut (*this).mutator_marking_state_.base,
                marked_bytes_deadline,
                time_deadline,
                MutatorMarkingState::retrace_marked_objects_worklist(&raw mut (*this).mutator_marking_state_),
                MarkerBase_ProcessWorklistsWithDeadline_Lambda_727 { this_: this },
            ) {
                return false;
            }
            saved_did_discover_new_ephemeron_pairs =
                BasicMarkingState::DidDiscoverNewEphemeronPairs(&raw const (*this).mutator_marking_state_.base);
            if !DrainWorklistWithBytesAndTimeDeadline_21_150_Local_Lambda(
                stats_collector,
                &raw mut (*this).mutator_marking_state_.base,
                marked_bytes_deadline,
                time_deadline,
                BasicMarkingState::ephemeron_pairs_for_processing_worklist(
                    &raw mut (*this).mutator_marking_state_.base,
                ),
                MarkerBase_ProcessWorklistsWithDeadline_Lambda_743 { this_: this },
            ) {
                return false;
            }
            if !(!Worklist_TraceDescriptor_512_Local::IsLocalAndGlobalEmpty(MarkingStateBase::marking_worklist(
                &raw mut (*this).mutator_marking_state_.base.base,
            )) || saved_did_discover_new_ephemeron_pairs)
            {
                break;
            }
        }
        true
    }
}

// Bailout objects may be complicated to trace and thus might take longer
// than other objects. Therefore we reduce the interval between deadline
// checks to guarantee the deadline is not exceeded. This block also ignores
// `marked_bytes_deadline` and instead forces marking of bailout objects
// independent of the actual schedule. We only respect time deadlines here.
pub const MarkerBase_ProcessWorklistsWithDeadline_marked_bytes_deadline_for_bailout_objects: usize = usize::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_ProcessWorklistsWithDeadline_Lambda_673 {
    pub this_: *mut MarkerBase,
}

impl MarkerBase_ProcessWorklistsWithDeadline_Lambda_673 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const MarkingWorklists_ConcurrentMarkingBailoutItem) {
        BasicMarkingState::AccountMarkedBytes_BasePage_ptr(
            &raw mut (*(*this).this_).mutator_marking_state_.base,
            BasePage::internal_FromPayload_void_ptr_18f29((*item).parameter as *mut rt::c_void),
            (*item).bailedout_size,
        );
        rt::known((*item).callback)(
            ((**((*this).this_ as *const *const MarkerBase_vtable)).visitor)((*this).this_),
            (*item).parameter,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_ProcessWorklistsWithDeadline_Lambda_687 {
    pub this_: *mut MarkerBase,
}

impl MarkerBase_ProcessWorklistsWithDeadline_Lambda_687 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::AccountMarkedBytes(&raw mut (*(*this).this_).mutator_marking_state_.base, header);
        DynamicallyTraceMarkedObject_0(
            ((**((*this).this_ as *const *const MarkerBase_vtable)).visitor)((*this).this_),
            header,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_ProcessWorklistsWithDeadline_Lambda_699 {
    pub this_: *mut MarkerBase,
}

impl MarkerBase_ProcessWorklistsWithDeadline_Lambda_699 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const TraceDescriptor) {
        let header: *const HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_b0838((*item).base_object_payload);
        BasicMarkingState::AccountMarkedBytes(&raw mut (*(*this).this_).mutator_marking_state_.base, header);
        rt::known((*item).callback)(
            ((**((*this).this_ as *const *const MarkerBase_vtable)).visitor)((*this).this_),
            (*item).base_object_payload,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_ProcessWorklistsWithDeadline_Lambda_714 {
    pub this_: *mut MarkerBase,
}

impl MarkerBase_ProcessWorklistsWithDeadline_Lambda_714 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::AccountMarkedBytes(&raw mut (*(*this).this_).mutator_marking_state_.base, header);
        DynamicallyTraceMarkedObject_0(
            ((**((*this).this_ as *const *const MarkerBase_vtable)).visitor)((*this).this_),
            header,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_ProcessWorklistsWithDeadline_Lambda_727 {
    pub this_: *mut MarkerBase,
}

impl MarkerBase_ProcessWorklistsWithDeadline_Lambda_727 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        // Retracing does not increment marked bytes as the object has
        // already been processed before.
        DynamicallyTraceMarkedObject_0(
            ((**((*this).this_ as *const *const MarkerBase_vtable)).visitor)((*this).this_),
            header,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_ProcessWorklistsWithDeadline_Lambda_743 {
    pub this_: *mut MarkerBase,
}

impl MarkerBase_ProcessWorklistsWithDeadline_Lambda_743 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const MarkingWorklists_EphemeronPairItem) {
        BasicMarkingState::ProcessEphemeron(
            &raw mut (*(*this).this_).mutator_marking_state_.base,
            (*item).key,
            (*item).value,
            (*item).value_desc,
            ((**((*this).this_ as *const *const MarkerBase_vtable)).visitor)((*this).this_),
        );
    }
}

impl MarkerBase {
    pub unsafe fn MarkNotFullyConstructedObjects(this: *mut Self) {
        // Parallel marking may still be running which is why atomic extraction is
        // required.
        let mut objects = rt::room!(flat_hash_set_c5c4);
        MarkingWorklists_ExternalMarkingWorklist::Extract_1(
            &raw mut objects,
            MarkingStateBase::not_fully_constructed_worklist(&raw mut (*this).mutator_marking_state_.base.base),
        );
        let _objects = rt::guard(&raw mut objects);
        if raw_hash_set_b627::empty(&raw const objects.base) {
            return;
        }
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_1_0::new(
            HeapBase::stats_collector(Self::heap(this)),
            StatsCollector::kMarkVisitNotFullyConstructedObjects,
        ));
        let mut begin_1 = raw_hash_set_b627::begin(&raw mut objects.base);
        let end_1 = raw_hash_set_b627::end(&raw mut objects.base);
        while container_internal_op_ne_iterator_ref_iterator_ref_5efe7(&raw const begin_1, &raw const end_1) {
            let object = *raw_hash_set_b627_iterator::op_deref(&raw const begin_1);
            // TraceConservativelyIfNeeded delegates to either in-construction or
            // fully constructed handling. Both handlers have their own marked bytes
            // accounting and markbit handling (bailout).
            ConservativeTracingVisitor::TraceConservativelyIfNeeded_HeapObjectHeader_ref(
                ((**(this as *const *const MarkerBase_vtable)).conservative_visitor)(this),
                object,
            );
            raw_hash_set_b627_iterator::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn ClearAllWorklistsForTesting(this: *mut Self) {
        MarkingWorklists::ClearForTesting(&raw mut (*this).marking_worklists_);
        let compaction_worklists = Compactor::compaction_worklists(HeapBase::compactor((*this).heap_));
        if !compaction_worklists.is_null() {
            CompactionWorklists::ClearForTesting(compaction_worklists);
        }
    }

    pub unsafe fn SetMainThreadMarkingDisabledForTesting(this: *mut Self, value: bool) {
        (*this).main_marking_disabled_for_testing_ = value;
    }

    pub unsafe fn WaitForConcurrentMarkingForTesting(this: *mut Self) {
        ConcurrentMarkerBase::Join(((**(this as *const *const MarkerBase_vtable)).concurrent_marker)(this));
    }
}

impl MarkerBase_PauseConcurrentMarkingScope {
    pub unsafe fn ctor(this: *mut Self, marker: *mut MarkerBase) {
        (*this).marker_ = marker;
        (*this).resume_on_exit_ = ConcurrentMarkerBase::Cancel(((**((*this).marker_
            as *const *const MarkerBase_vtable))
            .concurrent_marker)((*this).marker_));
    }

    pub unsafe fn dtor(this: *mut Self) {
        if (*this).resume_on_exit_ {
            ConcurrentMarkerBase::Start(((**((*this).marker_ as *const *const MarkerBase_vtable)).concurrent_marker)(
                (*this).marker_,
            ));
        }
    }
}

impl Marker {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, platform: *mut Platform, config: MarkingConfig) {
        MarkerBase::ctor(this as *mut MarkerBase, heap, platform, config);
        (*this).base.vptr = &raw const Marker_VTABLE.0.0.slots as *const rt::Table;
        MutatorMarkingVisitor::ctor(
            &raw mut (*this).marking_visitor_,
            heap,
            &raw mut (*this).base.mutator_marking_state_,
        );
        ConservativeMarkingVisitor::ctor(
            &raw mut (*this).conservative_marking_visitor_,
            heap,
            &raw mut (*this).base.mutator_marking_state_,
            &raw mut (*this).marking_visitor_.base.base.base,
        );
        (*this).schedule_ = IncrementalMarkingSchedule::Create(false);
        ConcurrentMarker::ctor(
            &raw mut (*this).concurrent_marker_,
            (*this).base.heap_,
            &raw mut (*this).base.marking_worklists_,
            (*this).schedule_.get(),
            (*this).base.platform_,
        );
    }
}

// Marking algorithm. Example for a valid call sequence creating the marking
// phase:
// 1. StartMarking()
// 2. AdvanceMarkingWithLimits() [Optional, depending on environment.]
// 3. EnterAtomicPause()
// 4. AdvanceMarkingWithLimits() [Optional]
// 5. EnterProcessGlobalAtomicPause()
// 6. AdvanceMarkingWithLimits()
// 7. LeaveAtomicPause()
//
// Alternatively, FinishMarking() combines steps 3.-7.
//
// The marker protects cross-thread roots from being created between 5.-7. This
// currently requires entering a process-global atomic pause.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_vtable {
    pub destroy: unsafe fn(*mut MarkerBase),
    pub delete: unsafe fn(*mut MarkerBase),
    pub visitor: unsafe fn(*mut MarkerBase) -> *mut Visitor,
    pub conservative_visitor: unsafe fn(*mut MarkerBase) -> *mut ConservativeTracingVisitor,
    pub stack_visitor: unsafe fn(*mut MarkerBase) -> *mut StackVisitor,
    pub concurrent_marker: unsafe fn(*mut MarkerBase) -> *mut ConcurrentMarkerBase,
    pub schedule: unsafe fn(*mut MarkerBase) -> *mut IncrementalMarkingSchedule,
    pub ScheduleIncrementalMarkingTask: unsafe fn(*mut MarkerBase),
    pub AdvanceMarkingOnAllocationImpl: unsafe fn(*mut MarkerBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase {
    pub vptr: *const rt::Table,
    pub heap_: *mut HeapBase,
    pub config_: MarkingConfig,
    pub platform_: *mut Platform,
    pub foreground_task_runner_: shared_ptr_TaskRunner,
    pub incremental_marking_handle_: SingleThreadedHandle,
    pub incremental_marking_allocation_observer_: MarkerBase_IncrementalMarkingAllocationObserver,
    pub marking_worklists_: MarkingWorklists,
    pub mutator_marking_state_: MutatorMarkingState,
    pub last_bytes_marked_: usize,
    pub is_marking_: bool,
    pub main_marking_disabled_for_testing_: bool,
    pub visited_cross_thread_persistents_in_atomic_pause_: bool,
    pub processed_cross_thread_weakness_: bool,
}

pub static MarkerBase_VTABLE: rt::Const<(rt::VTable<MarkerBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerBase_vtable {
        destroy: MarkerBase::dtor,
        delete: |p0| unsafe {
            MarkerBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visitor: |p0| rt::pure_virtual(),
        conservative_visitor: |p0| rt::pure_virtual(),
        stack_visitor: |p0| rt::pure_virtual(),
        concurrent_marker: |p0| rt::pure_virtual(),
        schedule: |p0| rt::pure_virtual(),
        ScheduleIncrementalMarkingTask: MarkerBase::ScheduleIncrementalMarkingTask,
        AdvanceMarkingOnAllocationImpl: MarkerBase::AdvanceMarkingOnAllocationImpl,
    },
},));

pub type MarkerBase_WriteBarrierType = i32;
pub mod marker_base_write_barrier_type {
    pub const kDijkstra: i32 = 0;
    pub const kSteele: i32 = 1;
}

// Pauses concurrent marking if running while this scope is active.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_PauseConcurrentMarkingScope {
    pub marker_: *mut MarkerBase,
    pub resume_on_exit_: bool,
}

impl MarkerBase {
    #[inline]
    pub unsafe fn To_UnifiedHeapMarker(this: *mut Self) -> *mut UnifiedHeapMarker { this as *mut UnifiedHeapMarker }

    // Returns the size of the bytes marked in the last invocation of
    // `AdvanceMarkingWithLimits()`.
    #[inline]
    pub unsafe fn last_bytes_marked(this: *const Self) -> usize { (*this).last_bytes_marked_ }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut HeapBase { (*this).heap_ }

    #[inline]
    pub unsafe fn Visitor(this: *mut Self) -> *mut Visitor {
        ((**(this as *const *const MarkerBase_vtable)).visitor)(this)
    }

    #[inline]
    pub unsafe fn IsMarking(this: *const Self) -> bool { (*this).is_marking_ }

    #[inline]
    pub unsafe fn MutatorMarkingStateForTesting(this: *mut Self) -> *mut MutatorMarkingState {
        &raw mut (*this).mutator_marking_state_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_IncrementalMarkingAllocationObserver_vtable {
    pub AllocatedObjectSizeIncreased: unsafe fn(*mut MarkerBase_IncrementalMarkingAllocationObserver, usize),
    pub AllocatedObjectSizeDecreased: unsafe fn(*mut MarkerBase_IncrementalMarkingAllocationObserver, usize),
    pub ResetAllocatedObjectSize: unsafe fn(*mut MarkerBase_IncrementalMarkingAllocationObserver, usize),
    pub AllocatedSizeIncreased: unsafe fn(*mut MarkerBase_IncrementalMarkingAllocationObserver, usize),
    pub AllocatedSizeDecreased: unsafe fn(*mut MarkerBase_IncrementalMarkingAllocationObserver, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkerBase_IncrementalMarkingAllocationObserver {
    pub base: StatsCollector_AllocationObserver,
    pub marker_: *mut MarkerBase,
    pub current_allocated_size_: usize,
}

pub static MarkerBase_IncrementalMarkingAllocationObserver_VTABLE: rt::Const<(
    rt::VTable<MarkerBase_IncrementalMarkingAllocationObserver_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkerBase_IncrementalMarkingAllocationObserver_vtable {
        AllocatedObjectSizeIncreased: MarkerBase_IncrementalMarkingAllocationObserver::AllocatedObjectSizeIncreased,
        AllocatedObjectSizeDecreased: |p0, p1| unsafe {
            StatsCollector_AllocationObserver::AllocatedObjectSizeDecreased(
                p0 as *mut StatsCollector_AllocationObserver,
                p1,
            )
        },
        ResetAllocatedObjectSize: |p0, p1| unsafe {
            StatsCollector_AllocationObserver::ResetAllocatedObjectSize(
                p0 as *mut StatsCollector_AllocationObserver,
                p1,
            )
        },
        AllocatedSizeIncreased: |p0, p1| unsafe {
            StatsCollector_AllocationObserver::AllocatedSizeIncreased(p0 as *mut StatsCollector_AllocationObserver, p1)
        },
        AllocatedSizeDecreased: |p0, p1| unsafe {
            StatsCollector_AllocationObserver::AllocatedSizeDecreased(p0 as *mut StatsCollector_AllocationObserver, p1)
        },
    },
},));

impl MarkerBase_IncrementalMarkingAllocationObserver {
    pub const kMinAllocatedBytesPerStep: usize = 256 * kKB;
}

impl MarkerBase {
    pub const kMaximumIncrementalStepDuration: TimeDelta = TimeDelta { delta_: 2000 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Marker {
    pub base: MarkerBase,
    pub marking_visitor_: MutatorMarkingVisitor,
    pub conservative_marking_visitor_: ConservativeMarkingVisitor,
    pub schedule_: unique_ptr_IncrementalMarkingSchedule,
    pub concurrent_marker_: ConcurrentMarker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Marker_vtable {
    pub destroy: unsafe fn(*mut Marker),
    pub delete: unsafe fn(*mut Marker),
    pub visitor: unsafe fn(*mut Marker) -> *mut Visitor,
    pub conservative_visitor: unsafe fn(*mut Marker) -> *mut ConservativeTracingVisitor,
    pub stack_visitor: unsafe fn(*mut Marker) -> *mut StackVisitor,
    pub concurrent_marker: unsafe fn(*mut Marker) -> *mut ConcurrentMarkerBase,
    pub schedule: unsafe fn(*mut Marker) -> *mut IncrementalMarkingSchedule,
    pub ScheduleIncrementalMarkingTask: unsafe fn(*mut Marker),
    pub AdvanceMarkingOnAllocationImpl: unsafe fn(*mut Marker),
}

pub static Marker_VTABLE: rt::Const<(rt::VTable<Marker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Marker_vtable {
        destroy: Marker::dtor,
        delete: |p0| unsafe {
            Marker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visitor: Marker::visitor,
        conservative_visitor: Marker::conservative_visitor,
        stack_visitor: Marker::stack_visitor,
        concurrent_marker: Marker::concurrent_marker,
        schedule: Marker::schedule,
        ScheduleIncrementalMarkingTask: |p0| unsafe {
            MarkerBase::ScheduleIncrementalMarkingTask(p0 as *mut MarkerBase)
        },
        AdvanceMarkingOnAllocationImpl: |p0| unsafe {
            MarkerBase::AdvanceMarkingOnAllocationImpl(p0 as *mut MarkerBase)
        },
    },
},));

impl Marker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentMarker::dtor(&raw mut (*this).concurrent_marker_);
        unique_ptr_IncrementalMarkingSchedule::dtor(&raw mut (*this).schedule_);
        ConservativeMarkingVisitor::dtor(&raw mut (*this).conservative_marking_visitor_);
        MutatorMarkingVisitor::dtor(&raw mut (*this).marking_visitor_);
        MarkerBase::dtor(this as *mut MarkerBase);
    }

    #[inline]
    pub unsafe fn visitor(this: *mut Self) -> *mut Visitor { &raw mut (*this).marking_visitor_.base.base.base }

    #[inline]
    pub unsafe fn conservative_visitor(this: *mut Self) -> *mut ConservativeTracingVisitor {
        &raw mut (*this).conservative_marking_visitor_.base_ConservativeTracingVisitor
    }

    #[inline]
    pub unsafe fn stack_visitor(this: *mut Self) -> *mut StackVisitor {
        &raw mut (*this).conservative_marking_visitor_.base_StackVisitor
    }

    #[inline]
    pub unsafe fn concurrent_marker(this: *mut Self) -> *mut ConcurrentMarkerBase {
        &raw mut (*this).concurrent_marker_.base
    }

    #[inline]
    pub unsafe fn schedule(this: *mut Self) -> *mut IncrementalMarkingSchedule { (*this).schedule_.get() }
}

impl MarkerBase {
    #[inline]
    pub unsafe fn WriteBarrierForObject_0(this: *mut Self, header: *mut HeapObjectHeader) {
        // The Dijkstra barrier bails out on marked objects.
        // The Steele barrier marks the object regardless of its current state.
        // It's important to make sure the object is marked here since unmarking
        // below for in construction objects expects a marked object.
        let was_already_marked: bool = !HeapObjectHeader::TryMarkAtomic(header);
        if 0 == marker_base_write_barrier_type::kDijkstra {
            if was_already_marked {
                return;
            }
        }
        // The barrier fired. Filter out in-construction objects here. This possibly
        // requires unmarking the object again.
        if HeapObjectHeader::IsInConstruction_0(header) {
            // In construction objects are traced only if they are unmarked. If marking
            // reaches this object again when it is fully constructed, it will re-mark
            // it and tracing it as a previously not fully constructed object would know
            // to bail out.
            HeapObjectHeader::Unmark_1(header);
            MarkingWorklists_ExternalMarkingWorklist::Push_1(
                MarkingStateBase::not_fully_constructed_worklist(&raw mut (*this).mutator_marking_state_.base.base),
                header,
            );
            return;
        }
        if 0 == marker_base_write_barrier_type::kDijkstra || !was_already_marked {
            // Push previously unmarked objects to the write barrier worklist, even for
            // the Steele barrier, since popping from that worklist would also update
            // the marked bytes counter.
            Worklist_HeapObjectHeader_ptr_64_Local::Push(
                BasicMarkingState::write_barrier_worklist(&raw mut (*this).mutator_marking_state_.base),
                header,
            );
        } else {
            Worklist_HeapObjectHeader_ptr_16_Local::Push(
                MutatorMarkingState::retrace_marked_objects_worklist(&raw mut (*this).mutator_marking_state_),
                header,
            );
        }
    }

    #[inline]
    pub unsafe fn WriteBarrierForObject_1(this: *mut Self, header: *mut HeapObjectHeader) {
        // The Dijkstra barrier bails out on marked objects.
        // The Steele barrier marks the object regardless of its current state.
        // It's important to make sure the object is marked here since unmarking
        // below for in construction objects expects a marked object.
        let was_already_marked: bool = !HeapObjectHeader::TryMarkAtomic(header);
        if 1 == marker_base_write_barrier_type::kDijkstra {
            if was_already_marked {
                return;
            }
        }
        // The barrier fired. Filter out in-construction objects here. This possibly
        // requires unmarking the object again.
        if HeapObjectHeader::IsInConstruction_0(header) {
            // In construction objects are traced only if they are unmarked. If marking
            // reaches this object again when it is fully constructed, it will re-mark
            // it and tracing it as a previously not fully constructed object would know
            // to bail out.
            HeapObjectHeader::Unmark_1(header);
            MarkingWorklists_ExternalMarkingWorklist::Push_1(
                MarkingStateBase::not_fully_constructed_worklist(&raw mut (*this).mutator_marking_state_.base.base),
                header,
            );
            return;
        }
        if 1 == marker_base_write_barrier_type::kDijkstra || !was_already_marked {
            // Push previously unmarked objects to the write barrier worklist, even for
            // the Steele barrier, since popping from that worklist would also update
            // the marked bytes counter.
            Worklist_HeapObjectHeader_ptr_64_Local::Push(
                BasicMarkingState::write_barrier_worklist(&raw mut (*this).mutator_marking_state_.base),
                header,
            );
        } else {
            Worklist_HeapObjectHeader_ptr_16_Local::Push(
                MutatorMarkingState::retrace_marked_objects_worklist(&raw mut (*this).mutator_marking_state_),
                header,
            );
        }
    }
}
