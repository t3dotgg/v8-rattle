// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/concurrent-marker.cc, src/heap/cppgc-internal/concurrent-marker.h

use crate::include::cppgc::platform::{Platform, Platform_vtable};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle, JobHandle_vtable, JobTask, TaskPriority, task_priority,
};
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_1619, make_unique_2ace, unique_ptr_JobHandle, unique_ptr_Visitor,
};
use crate::src::heap::base::incremental_marking_schedule::{
    IncrementalMarkingSchedule, IncrementalMarkingSchedule_kEstimatedMarkingTime_,
};
use crate::src::heap::base::worklist::{
    Worklist_EphemeronPairItem_64_Local, Worklist_HeapObjectHeader_ptr_16, Worklist_HeapObjectHeader_ptr_16_Local,
    Worklist_HeapObjectHeader_ptr_64, Worklist_HeapObjectHeader_ptr_64_Local, Worklist_TraceDescriptor_512,
    Worklist_TraceDescriptor_512_Local,
};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, ConcurrentMarkingState, DynamicallyTraceMarkedObject_1, MarkingStateBase,
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_41b32,
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_6d148,
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_be66f,
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_f9fef,
};
use crate::src::heap::cppgc_internal::marking_worklists::{MarkingWorklists, MarkingWorklists_EphemeronPairItem};
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector, StatsCollector_InternalScope_0_1, StatsCollector_InternalScope_1_1,
};

pub const kMarkingScheduleRatioBeforeConcurrentPriorityIncrease: f64 = 0.5;

pub unsafe fn DrainWorklistWithYielding_4_750_Local_Lambda(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut Worklist_EphemeronPairItem_64_Local,
    callback: ConcurrentMarkingTask_ProcessWorklists_Lambda_166,
) -> bool {
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_6d148(
        DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_34 { concurrent_marker, marking_state, job_delegate },
        DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_39 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithYielding_5_750_Local_Lambda(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut Worklist_TraceDescriptor_512_Local,
    callback: ConcurrentMarkingTask_ProcessWorklists_Lambda_131,
) -> bool {
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_41b32(
        DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_34 { concurrent_marker, marking_state, job_delegate },
        DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_39 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithYielding_6_750_Local_Lambda(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut Worklist_HeapObjectHeader_ptr_16_Local,
    callback: ConcurrentMarkingTask_ProcessWorklists_Lambda_117,
) -> bool {
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_be66f(
        DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_34 { concurrent_marker, marking_state, job_delegate },
        DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_39 { stats_collector },
        worklist_local,
        callback,
    )
}

pub unsafe fn DrainWorklistWithYielding_7_750_Local_Lambda(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut Worklist_HeapObjectHeader_ptr_64_Local,
    callback: ConcurrentMarkingTask_ProcessWorklists_Lambda_151,
) -> bool {
    internal_DrainWorklistWithPredicate_750_Lambda_Lambda_Local_Lambda_Lambda_Lambda_Local_ref_Lambda_494_f9fef(
        DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_34 { concurrent_marker, marking_state, job_delegate },
        DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_39 { stats_collector },
        worklist_local,
        callback,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_34 {
    pub concurrent_marker: *mut ConcurrentMarkerBase,
    pub marking_state: *mut ConcurrentMarkingState,
    pub job_delegate: *mut JobDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_34 {
    pub concurrent_marker: *mut ConcurrentMarkerBase,
    pub marking_state: *mut ConcurrentMarkingState,
    pub job_delegate: *mut JobDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_34 {
    pub concurrent_marker: *mut ConcurrentMarkerBase,
    pub marking_state: *mut ConcurrentMarkingState,
    pub job_delegate: *mut JobDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_34 {
    pub concurrent_marker: *mut ConcurrentMarkerBase,
    pub marking_state: *mut ConcurrentMarkingState,
    pub job_delegate: *mut JobDelegate,
}

impl DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_34 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ConcurrentMarkerBase::AddConcurrentlyMarkedBytes(
            (*this).concurrent_marker,
            BasicMarkingState::RecentlyMarkedBytes((*this).marking_state as *mut BasicMarkingState),
        );
        ((**((*this).job_delegate as *const *const JobDelegate_vtable)).ShouldYield)((*this).job_delegate)
    }
}

impl DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_34 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ConcurrentMarkerBase::AddConcurrentlyMarkedBytes(
            (*this).concurrent_marker,
            BasicMarkingState::RecentlyMarkedBytes((*this).marking_state as *mut BasicMarkingState),
        );
        ((**((*this).job_delegate as *const *const JobDelegate_vtable)).ShouldYield)((*this).job_delegate)
    }
}

impl DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_34 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ConcurrentMarkerBase::AddConcurrentlyMarkedBytes(
            (*this).concurrent_marker,
            BasicMarkingState::RecentlyMarkedBytes((*this).marking_state as *mut BasicMarkingState),
        );
        ((**((*this).job_delegate as *const *const JobDelegate_vtable)).ShouldYield)((*this).job_delegate)
    }
}

impl DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_34 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ConcurrentMarkerBase::AddConcurrentlyMarkedBytes(
            (*this).concurrent_marker,
            BasicMarkingState::RecentlyMarkedBytes((*this).marking_state as *mut BasicMarkingState),
        );
        ((**((*this).job_delegate as *const *const JobDelegate_vtable)).ShouldYield)((*this).job_delegate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_39 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_39 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_39 {
    pub stats_collector: *mut StatsCollector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_39 {
    pub stats_collector: *mut StatsCollector,
}

impl DrainWorklistWithYielding_5_750_Local_Lambda_Lambda_39 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_1, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_1::new((*this).stats_collector, 5);
    }
}

impl DrainWorklistWithYielding_6_750_Local_Lambda_Lambda_39 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_1, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_1::new((*this).stats_collector, 6);
    }
}

impl DrainWorklistWithYielding_7_750_Local_Lambda_Lambda_39 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_1, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_1::new((*this).stats_collector, 7);
    }
}

impl DrainWorklistWithYielding_4_750_Local_Lambda_Lambda_39 {
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollector_InternalScope_1_1, this: *const Self) {
        *ret = StatsCollector_InternalScope_1_1::new((*this).stats_collector, 4);
    }
}

pub unsafe fn WorkSizeForConcurrentMarking(marking_worklists: *mut MarkingWorklists) -> usize {
    Worklist_TraceDescriptor_512::Size(MarkingWorklists::marking_worklist(marking_worklists))
        .wrapping_add(Worklist_HeapObjectHeader_ptr_64::Size(MarkingWorklists::write_barrier_worklist(
            marking_worklists,
        )))
        .wrapping_add(Worklist_HeapObjectHeader_ptr_16::Size(
            MarkingWorklists::previously_not_fully_constructed_worklist(marking_worklists),
        ))
}

// Checks whether worklists' global pools hold any segment a concurrent marker
// can steal. This is called before the concurrent marker holds any Locals, so
// no need to check local segments.
pub unsafe fn HasWorkForConcurrentMarking(marking_worklists: *mut MarkingWorklists) -> bool {
    !Worklist_TraceDescriptor_512::IsEmpty(MarkingWorklists::marking_worklist(marking_worklists))
        || !Worklist_HeapObjectHeader_ptr_64::IsEmpty(MarkingWorklists::write_barrier_worklist(marking_worklists))
        || !Worklist_HeapObjectHeader_ptr_16::IsEmpty(MarkingWorklists::previously_not_fully_constructed_worklist(
            marking_worklists,
        ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask {
    pub base: JobTask,
    pub concurrent_marker_: *mut ConcurrentMarkerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTask),
    pub delete: unsafe fn(*mut ConcurrentMarkingTask),
    pub Run: unsafe fn(*mut ConcurrentMarkingTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ConcurrentMarkingTask, usize) -> usize,
}

pub static ConcurrentMarkingTask_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingTask_vtable {
            destroy: ConcurrentMarkingTask::dtor,
            delete: |p0| unsafe {
                ConcurrentMarkingTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentMarkingTask::Run,
            GetMaxConcurrency: ConcurrentMarkingTask::GetMaxConcurrency,
        },
    },));

impl ConcurrentMarkingTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    pub unsafe fn new(concurrent_marker: *mut ConcurrentMarkerBase) -> Self {
        let mut this = Self { base: JobTask::new(), concurrent_marker_: concurrent_marker };
        this.base.vptr = &raw const ConcurrentMarkingTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn Run(this: *mut Self, job_delegate: *mut JobDelegate) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope_0_1::new(
            HeapBase::stats_collector(ConcurrentMarkerBase::heap((*this).concurrent_marker_)),
            StatsCollector::kConcurrentMark,
        ));
        if !HasWorkForConcurrentMarking(ConcurrentMarkerBase::marking_worklists((*this).concurrent_marker_)) {
            return;
        }
        rt::large!(concurrent_marking_state, ConcurrentMarkingState);
        ConcurrentMarkingState::ctor(
            concurrent_marking_state,
            ConcurrentMarkerBase::heap((*this).concurrent_marker_),
            ConcurrentMarkerBase::marking_worklists((*this).concurrent_marker_),
            Compactor::compaction_worklists(HeapBase::compactor(ConcurrentMarkerBase::heap(
                (*this).concurrent_marker_,
            ))),
        );
        let _concurrent_marking_state = rt::guard(concurrent_marking_state);
        let mut concurrent_marking_visitor: unique_ptr_Visitor =
            ((**((*this).concurrent_marker_ as *const *const ConcurrentMarkerBase_vtable))
                .CreateConcurrentMarkingVisitor)((*this).concurrent_marker_, concurrent_marking_state);
        let _concurrent_marking_visitor = rt::guard(&raw mut concurrent_marking_visitor);
        Self::ProcessWorklists(
            this,
            job_delegate,
            concurrent_marking_state,
            concurrent_marking_visitor.op_deref_Visitor_ptr_0(),
        );
        ConcurrentMarkerBase::AddConcurrentlyMarkedBytes(
            (*this).concurrent_marker_,
            BasicMarkingState::RecentlyMarkedBytes(concurrent_marking_state as *mut BasicMarkingState),
        );
        BasicMarkingState::Publish(concurrent_marking_state as *mut BasicMarkingState);
    }

    pub unsafe fn GetMaxConcurrency(this: *const Self, current_worker_count: usize) -> usize {
        WorkSizeForConcurrentMarking(ConcurrentMarkerBase::marking_worklists((*this).concurrent_marker_))
            .wrapping_add(current_worker_count)
    }

    pub unsafe fn ProcessWorklists(
        this: *mut Self,
        job_delegate: *mut JobDelegate,
        concurrent_marking_state: *mut ConcurrentMarkingState,
        concurrent_marking_visitor: *mut Visitor,
    ) {
        let stats_collector = HeapBase::stats_collector(ConcurrentMarkerBase::heap((*this).concurrent_marker_));
        loop {
            if !DrainWorklistWithYielding_6_750_Local_Lambda(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker_,
                BasicMarkingState::previously_not_fully_constructed_worklist(
                    concurrent_marking_state as *mut BasicMarkingState,
                ),
                ConcurrentMarkingTask_ProcessWorklists_Lambda_117 {
                    concurrent_marking_state,
                    concurrent_marking_visitor,
                },
            ) {
                return;
            }
            if !DrainWorklistWithYielding_5_750_Local_Lambda(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker_,
                MarkingStateBase::marking_worklist(concurrent_marking_state as *mut MarkingStateBase),
                ConcurrentMarkingTask_ProcessWorklists_Lambda_131 {
                    concurrent_marking_state,
                    concurrent_marking_visitor,
                },
            ) {
                return;
            }
            if !DrainWorklistWithYielding_7_750_Local_Lambda(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker_,
                BasicMarkingState::write_barrier_worklist(concurrent_marking_state as *mut BasicMarkingState),
                ConcurrentMarkingTask_ProcessWorklists_Lambda_151 {
                    concurrent_marking_state,
                    concurrent_marking_visitor,
                },
            ) {
                return;
            }
            if !DrainWorklistWithYielding_4_750_Local_Lambda(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker_,
                BasicMarkingState::ephemeron_pairs_for_processing_worklist(
                    concurrent_marking_state as *mut BasicMarkingState,
                ),
                ConcurrentMarkingTask_ProcessWorklists_Lambda_166 {
                    concurrent_marking_state,
                    concurrent_marking_visitor,
                },
            ) {
                return;
            }
            if Worklist_TraceDescriptor_512_Local::IsLocalAndGlobalEmpty(MarkingStateBase::marking_worklist(
                concurrent_marking_state as *mut MarkingStateBase,
            )) {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask_ProcessWorklists_Lambda_117 {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTask_ProcessWorklists_Lambda_117 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::AccountMarkedBytes((*this).concurrent_marking_state as *mut BasicMarkingState, header);
        DynamicallyTraceMarkedObject_1((*this).concurrent_marking_visitor, header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask_ProcessWorklists_Lambda_131 {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTask_ProcessWorklists_Lambda_131 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const TraceDescriptor) {
        let header: *const HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_b0838((*item).base_object_payload);
        BasicMarkingState::AccountMarkedBytes((*this).concurrent_marking_state as *mut BasicMarkingState, header);
        rt::known((*item).callback)((*this).concurrent_marking_visitor, (*item).base_object_payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask_ProcessWorklists_Lambda_151 {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTask_ProcessWorklists_Lambda_151 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::AccountMarkedBytes((*this).concurrent_marking_state as *mut BasicMarkingState, header);
        DynamicallyTraceMarkedObject_1((*this).concurrent_marking_visitor, header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask_ProcessWorklists_Lambda_166 {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTask_ProcessWorklists_Lambda_166 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const MarkingWorklists_EphemeronPairItem) {
        BasicMarkingState::ProcessEphemeron(
            (*this).concurrent_marking_state as *mut BasicMarkingState,
            (*item).key,
            (*item).value,
            (*item).value_desc,
            (*this).concurrent_marking_visitor,
        );
    }
}

impl ConcurrentMarkerBase {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        incremental_marking_schedule: *mut IncrementalMarkingSchedule,
        platform: *mut Platform,
    ) {
        (*this).vptr = &raw const ConcurrentMarkerBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).marking_worklists_ = marking_worklists;
        (*this).incremental_marking_schedule_ = incremental_marking_schedule;
        (*this).platform_ = platform;
        (*this).concurrent_marking_handle_ =
            unique_ptr_JobHandle::new_default_delete_JobHandle_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).concurrently_marked_bytes_ = atomic_usize::new_usize(0);
        (*this).concurrent_marking_priority_increased_ = false;
    }

    pub unsafe fn Start(this: *mut Self) {
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
            &raw mut (*this).concurrent_marking_handle_,
            &mut rt::scoped(((**((*this).platform_ as *const *const Platform_vtable)).PostJob)(
                (*this).platform_,
                task_priority::kUserVisible,
                rt::same_bytes(__Cr_unique_ptr_JobTask_1a2db::new_9148(&mut rt::scoped(make_unique_1619(this)).0)),
            ))
            .0,
        );
        IncrementalMarkingSchedule::NotifyConcurrentMarkingStart((*this).incremental_marking_schedule_);
    }

    pub unsafe fn Join(this: *mut Self) -> bool {
        if !(*this).concurrent_marking_handle_.to_bool()
            || !{
                let this_1 = (*this).concurrent_marking_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
        {
            return false;
        }
        let this_2 = (*this).concurrent_marking_handle_.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
        true
    }

    pub unsafe fn Cancel(this: *mut Self) -> bool {
        if !(*this).concurrent_marking_handle_.to_bool()
            || !{
                let this_1 = (*this).concurrent_marking_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
        {
            return false;
        }
        let this_2 = (*this).concurrent_marking_handle_.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).Cancel)(this_2);
        true
    }

    pub unsafe fn IsActive(this: *const Self) -> bool {
        (*this).concurrent_marking_handle_.to_bool() && {
            let this_1 = (*this).concurrent_marking_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
        }
    }

    pub unsafe fn AddConcurrentlyMarkedBytes(this: *mut Self, marked_bytes: usize) {
        __atomic_base_usize_1::fetch_add(
            &raw mut (*this).concurrently_marked_bytes_.base,
            marked_bytes,
            memory_order_relaxed,
        );
        IncrementalMarkingSchedule::AddConcurrentlyMarkedBytes(Self::incremental_marking_schedule(this), marked_bytes);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const ConcurrentMarkerBase_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(
            !(*this).concurrent_marking_handle_.to_bool()
                || !{
                    let this_1 = (*this).concurrent_marking_handle_.op_arrow();
                    ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
                },
            V8_Fatal,
            c"concurrent_marking_handle_ implies !concurrent_marking_handle_->IsValid()"
        );
        unique_ptr_JobHandle::dtor(&raw mut (*this).concurrent_marking_handle_);
    }

    pub unsafe fn NotifyIncrementalMutatorStepCompleted(this: *mut Self) {
        if HasWorkForConcurrentMarking((*this).marking_worklists_) {
            // Notifies the scheduler that max concurrency might have increased.
            // This will adjust the number of markers if necessary.
            Self::IncreaseMarkingPriorityIfNeeded(this);
            let this_1 = (*this).concurrent_marking_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
        }
    }

    pub unsafe fn NotifyOfWorkIfNeeded(this: *mut Self, priority: TaskPriority) {
        if HasWorkForConcurrentMarking((*this).marking_worklists_) {
            let this_1 = (*this).concurrent_marking_handle_.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).UpdatePriority)(this_1, priority);
            let this_2 = (*this).concurrent_marking_handle_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_2);
        }
    }

    pub unsafe fn IncreaseMarkingPriorityIfNeeded(this: *mut Self) {
        let this_1 = (*this).concurrent_marking_handle_.op_arrow() as *const JobHandle;
        if !((**(this_1 as *const *const JobHandle_vtable)).UpdatePriorityEnabled)(this_1)
            || (*this).concurrent_marking_priority_increased_
        {
            return;
        }
        // If concurrent tasks aren't executed, it might delay GC finalization. As
        // long as GC is active so is the write barrier, which incurs a performance
        // cost. Marking is estimated to take overall
        // |MarkingSchedulingOracle::kEstimatedMarkingTime|. If concurrent marking
        // tasks have not reported any progress (i.e. the concurrently marked bytes
        // count as not changed) in over
        // |kMarkingScheduleRatioBeforeConcurrentPriorityIncrease| of that expected
        // duration, we increase the concurrent task priority for the duration of the
        // current GC. This is meant to prevent the GC from exceeding it's expected
        // end time.
        let time_delta =
            IncrementalMarkingSchedule::GetTimeSinceLastConcurrentMarkingUpdate((*this).incremental_marking_schedule_);
        if !time_delta.IsZero()
            && TimeDelta::InMillisecondsF(&raw const time_delta)
                > TimeDelta::InMillisecondsF(IncrementalMarkingSchedule_kEstimatedMarkingTime_.p())
                    * kMarkingScheduleRatioBeforeConcurrentPriorityIncrease
        {
            let this_2 = (*this).concurrent_marking_handle_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).UpdatePriority)(this_2, task_priority::kUserBlocking);
            (*this).concurrent_marking_priority_increased_ = true;
        }
    }
}

impl ConcurrentMarker {
    pub unsafe fn CreateConcurrentMarkingVisitor(
        this: *const Self,
        marking_state: *mut ConcurrentMarkingState,
    ) -> unique_ptr_Visitor {
        unique_ptr_Visitor::new_7239(
            &mut rt::scoped(make_unique_2ace(
                ConcurrentMarkerBase::heap(this as *const ConcurrentMarkerBase),
                marking_state,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerBase_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkerBase),
    pub delete: unsafe fn(*mut ConcurrentMarkerBase),
    pub CreateConcurrentMarkingVisitor:
        unsafe fn(*const ConcurrentMarkerBase, *mut ConcurrentMarkingState) -> unique_ptr_Visitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerBase {
    pub vptr: *const rt::Table,
    pub heap_: *mut HeapBase,
    pub marking_worklists_: *mut MarkingWorklists,
    pub incremental_marking_schedule_: *mut IncrementalMarkingSchedule,
    pub platform_: *mut Platform,
    // The job handle doubles as flag to denote concurrent marking was started.
    pub concurrent_marking_handle_: unique_ptr_JobHandle,
    pub concurrently_marked_bytes_: atomic_usize,
    pub concurrent_marking_priority_increased_: bool,
}

pub static ConcurrentMarkerBase_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkerBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkerBase_vtable {
            destroy: ConcurrentMarkerBase::dtor,
            delete: |p0| unsafe {
                ConcurrentMarkerBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CreateConcurrentMarkingVisitor: |p0, p1| rt::pure_virtual(),
        },
    },));

impl ConcurrentMarkerBase {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut HeapBase { (*this).heap_ }

    #[inline]
    pub unsafe fn marking_worklists(this: *const Self) -> *mut MarkingWorklists { (*this).marking_worklists_ }

    #[inline]
    pub unsafe fn incremental_marking_schedule(this: *const Self) -> *mut IncrementalMarkingSchedule {
        (*this).incremental_marking_schedule_
    }

    #[inline]
    pub unsafe fn concurrently_marked_bytes(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).concurrently_marked_bytes_.base.base, memory_order_relaxed)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarker {
    pub base: ConcurrentMarkerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarker_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarker),
    pub delete: unsafe fn(*mut ConcurrentMarker),
    pub CreateConcurrentMarkingVisitor:
        unsafe fn(*const ConcurrentMarker, *mut ConcurrentMarkingState) -> unique_ptr_Visitor,
}

pub static ConcurrentMarker_VTABLE: rt::Const<(rt::VTable<ConcurrentMarker_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarker_vtable {
        destroy: ConcurrentMarker::dtor,
        delete: |p0| unsafe {
            ConcurrentMarker::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateConcurrentMarkingVisitor: ConcurrentMarker::CreateConcurrentMarkingVisitor,
    },
},));

impl ConcurrentMarker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConcurrentMarkerBase::dtor(this as *mut ConcurrentMarkerBase); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        incremental_marking_schedule: *mut IncrementalMarkingSchedule,
        platform: *mut Platform,
    ) {
        ConcurrentMarkerBase::ctor(
            this as *mut ConcurrentMarkerBase,
            heap,
            marking_worklists,
            incremental_marking_schedule,
            platform,
        );
        (*this).base.vptr = &raw const ConcurrentMarker_VTABLE.0.0.slots as *const rt::Table;
    }
}
