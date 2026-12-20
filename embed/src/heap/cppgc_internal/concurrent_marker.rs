// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/concurrent-marker.cc, src/heap/cppgc-internal/concurrent-marker.h
// What libv8.so has in another form than src/heap/cppgc_internal/concurrent_marker.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable};

pub unsafe fn drain_worklist_with_yielding_concurrent_mark_process_ephemeron_worklist(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut WorklistLocal<EphemeronPairItem, 64>,
    callback: impl Fn(*const EphemeronPairItem) + Copy,
) -> bool {
    drain_worklist_with_predicate_750_3(
        move || -> bool {
            ConcurrentMarkerBase::add_concurrently_marked_bytes(
                concurrent_marker,
                BasicMarkingState::recently_marked_bytes(marking_state as *mut BasicMarkingState),
            );
            ((**(job_delegate as *const *const JobDelegateVtable)).should_yield)(job_delegate)
        },
        move |ret: *mut InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >| {
            *ret = InternalScope::<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >::new(stats_collector, ConcurrentScopeId::ConcurrentMarkProcessEphemeronWorklist);
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_yielding_concurrent_mark_process_marking_worklist(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut WorklistLocal<TraceDescriptor, 512>,
    callback: impl Fn(*const TraceDescriptor) + Copy,
) -> bool {
    drain_worklist_with_predicate_750_2(
        move || -> bool {
            ConcurrentMarkerBase::add_concurrently_marked_bytes(
                concurrent_marker,
                BasicMarkingState::recently_marked_bytes(marking_state as *mut BasicMarkingState),
            );
            ((**(job_delegate as *const *const JobDelegateVtable)).should_yield)(job_delegate)
        },
        move |ret: *mut InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >| {
            *ret = InternalScope::<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >::new(stats_collector, ConcurrentScopeId::ConcurrentMarkProcessMarkingWorklist);
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_yielding(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut WorklistLocal<*mut HeapObjectHeader, 16>,
    callback: impl Fn(*mut HeapObjectHeader) + Copy,
) -> bool {
    drain_worklist_with_predicate_750::<16>(
        move || -> bool {
            ConcurrentMarkerBase::add_concurrently_marked_bytes(
                concurrent_marker,
                BasicMarkingState::recently_marked_bytes(marking_state as *mut BasicMarkingState),
            );
            ((**(job_delegate as *const *const JobDelegateVtable)).should_yield)(job_delegate)
        },
        move |ret: *mut InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >| {
            *ret = InternalScope::<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >::new(
                stats_collector, ConcurrentScopeId::ConcurrentMarkProcessNotFullyconstructedWorklist
            );
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_yielding_concurrent_mark_process_write_barrier_worklist(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut WorklistLocal<*mut HeapObjectHeader, 64>,
    callback: impl Fn(*mut HeapObjectHeader) + Copy,
) -> bool {
    drain_worklist_with_predicate_750::<64>(
        move || -> bool {
            ConcurrentMarkerBase::add_concurrently_marked_bytes(
                concurrent_marker,
                BasicMarkingState::recently_marked_bytes(marking_state as *mut BasicMarkingState),
            );
            ((**(job_delegate as *const *const JobDelegateVtable)).should_yield)(job_delegate)
        },
        move |ret: *mut InternalScope<
            { TraceCategory::Disabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >| {
            *ret = InternalScope::<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >::new(stats_collector, ConcurrentScopeId::ConcurrentMarkProcessWriteBarrierWorklist);
        },
        worklist_local,
        callback,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut ConcurrentMarkingTask),
    pub delete: unsafe extern "C" fn(*mut ConcurrentMarkingTask),
    pub run: unsafe extern "C" fn(*mut ConcurrentMarkingTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const ConcurrentMarkingTask, usize) -> usize,
}

unsafe extern "C" fn concurrent_marking_task_vtable_destroy(p0: *mut ConcurrentMarkingTask) {
    ConcurrentMarkingTask::destroy(p0)
}

unsafe extern "C" fn concurrent_marking_task_vtable_delete(p0: *mut ConcurrentMarkingTask) {
    ConcurrentMarkingTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn concurrent_marking_task_vtable_run(p0: *mut ConcurrentMarkingTask, p1: *mut JobDelegate) {
    ConcurrentMarkingTask::run(p0, p1)
}

unsafe extern "C" fn concurrent_marking_task_vtable_get_max_concurrency(
    p0: *const ConcurrentMarkingTask,
    p1: usize,
) -> usize {
    ConcurrentMarkingTask::get_max_concurrency(p0, p1)
}

pub static CONCURRENT_MARKING_TASK_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingTaskVtable {
            destroy: concurrent_marking_task_vtable_destroy,
            delete: concurrent_marking_task_vtable_delete,
            run: concurrent_marking_task_vtable_run,
            get_max_concurrency: concurrent_marking_task_vtable_get_max_concurrency,
        },
    },));

impl ConcurrentMarkingTask {
    pub unsafe fn process_worklists(
        this: *mut Self,
        job_delegate: *mut JobDelegate,
        concurrent_marking_state: *mut ConcurrentMarkingState,
        concurrent_marking_visitor: *mut Visitor,
    ) {
        let stats_collector = HeapBase::stats_collector(ConcurrentMarkerBase::heap((*this).concurrent_marker));
        loop {
            if !drain_worklist_with_yielding(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                BasicMarkingState::previously_not_fully_constructed_worklist(
                    concurrent_marking_state as *mut BasicMarkingState,
                ),
                move |header: *mut HeapObjectHeader| {
                    BasicMarkingState::account_marked_bytes(concurrent_marking_state as *mut BasicMarkingState, header);
                    dynamically_trace_marked_object::<{ AccessMode::Atomic as u8 }>(concurrent_marking_visitor, header);
                },
            ) {
                return;
            }
            if !drain_worklist_with_yielding_concurrent_mark_process_marking_worklist(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                MarkingStateBase::marking_worklist(concurrent_marking_state as *mut MarkingStateBase),
                move |item: *const TraceDescriptor| {
                    let header = HeapObjectHeader::from_object((*item).base_object_payload);
                    BasicMarkingState::account_marked_bytes(concurrent_marking_state as *mut BasicMarkingState, header);
                    rt::known((*item).callback)(concurrent_marking_visitor, (*item).base_object_payload);
                },
            ) {
                return;
            }
            if !drain_worklist_with_yielding_concurrent_mark_process_write_barrier_worklist(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                BasicMarkingState::write_barrier_worklist(concurrent_marking_state as *mut BasicMarkingState),
                move |header: *mut HeapObjectHeader| {
                    BasicMarkingState::account_marked_bytes(concurrent_marking_state as *mut BasicMarkingState, header);
                    dynamically_trace_marked_object::<{ AccessMode::Atomic as u8 }>(concurrent_marking_visitor, header);
                },
            ) {
                return;
            }
            if !drain_worklist_with_yielding_concurrent_mark_process_ephemeron_worklist(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                BasicMarkingState::ephemeron_pairs_for_processing_worklist(
                    concurrent_marking_state as *mut BasicMarkingState,
                ),
                move |item: *const EphemeronPairItem| {
                    BasicMarkingState::process_ephemeron(
                        concurrent_marking_state as *mut BasicMarkingState,
                        (*item).key,
                        (*item).value,
                        (*item).value_desc,
                        concurrent_marking_visitor,
                    );
                },
            ) {
                return;
            }
            if WorklistLocal::<TraceDescriptor, 512>::is_local_and_global_empty(MarkingStateBase::marking_worklist(
                concurrent_marking_state as *mut MarkingStateBase,
            )) {
                break;
            }
        }
    }
}

impl ConcurrentMarkerBase {
    pub unsafe fn start(this: *mut Self) {
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move_job_handle(
            &raw mut (*this).concurrent_marking_handle,
            &mut rt::scoped(rt::same_bytes::<_, unique_ptr<JobHandle, default_delete<JobHandle>>>(
                ((**((*this).platform as *const *const PlatformVtable)).post_job)(
                    (*this).platform,
                    TaskPriority::UserVisible as u8,
                    rt::same_bytes(unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                        unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>,
                        ConcurrentMarkingTask,
                    >(
                        &mut rt::scoped(make_unique::<
                            ConcurrentMarkingTask,
                            unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>,
                        >(ConcurrentMarkingTask::new(this)))
                        .0,
                    )),
                ),
            ))
            .0,
        );
        IncrementalMarkingSchedule::notify_concurrent_marking_start((*this).incremental_marking_schedule);
    }

    /// Returns whether the job has been joined.
    pub unsafe fn join(this: *mut Self) -> bool {
        if !(*this).concurrent_marking_handle.to_bool()
            || !{
                let object = (*this).concurrent_marking_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return false;
        }
        let object = (*this).concurrent_marking_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
        true
    }

    /// Returns whether the job has been cancelled.
    pub unsafe fn cancel(this: *mut Self) -> bool {
        if !(*this).concurrent_marking_handle.to_bool()
            || !{
                let object = (*this).concurrent_marking_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).is_valid)(object)
            }
        {
            return false;
        }
        let object = (*this).concurrent_marking_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).cancel)(object);
        true
    }

    pub unsafe fn is_active(this: *const Self) -> bool {
        (*this).concurrent_marking_handle.to_bool() && {
            let object = (*this).concurrent_marking_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).is_valid)(object)
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONCURRENT_MARKER_BASE_VTABLE);
        rt::check!(
            !(*this).concurrent_marking_handle.to_bool()
                || !{
                    let object = (*this).concurrent_marking_handle.arrow();
                    ((**(object as *const *const JobHandleVtable)).is_valid)(object)
                },
            v8_fatal,
            c"concurrent_marking_handle_ implies !concurrent_marking_handle_->IsValid()"
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy_job_handle(
            &raw mut (*this).concurrent_marking_handle,
        );
    }

    pub unsafe fn notify_incremental_mutator_step_completed(this: *mut Self) {
        if has_work_for_concurrent_marking((*this).marking_worklists) {
            // Notifies the scheduler that max concurrency might have increased.
            // This will adjust the number of markers if necessary.
            Self::increase_marking_priority_if_needed(this);
            let object = (*this).concurrent_marking_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
    }

    pub unsafe fn notify_of_work_if_needed(this: *mut Self, priority: TaskPriority) {
        if has_work_for_concurrent_marking((*this).marking_worklists) {
            let object = (*this).concurrent_marking_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).update_priority)(object, priority as u8);
            let object_2 = (*this).concurrent_marking_handle.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).notify_concurrency_increase)(object_2);
        }
    }

    pub unsafe fn increase_marking_priority_if_needed(this: *mut Self) {
        let object = (*this).concurrent_marking_handle.arrow() as *const JobHandle;
        if !((**(object as *const *const JobHandleVtable)).update_priority_enabled)(object)
            || (*this).concurrent_marking_priority_increased
        {
            return;
        }
        // If concurrent tasks aren't executed, it might delay GC finalization. As
        // long as GC is active so is the write barrier, which incurs a performance
        // cost. Marking is estimated to take overall
        // |MarkingSchedulingOracle::ESTIMATED_MARKING_TIME|. If concurrent marking
        // tasks have not reported any progress (i.e. the concurrently marked bytes
        // count as not changed) in over
        // |MARKING_SCHEDULE_RATIO_BEFORE_CONCURRENT_PRIORITY_INCREASE| of that expected
        // duration, we increase the concurrent task priority for the duration of the
        // current GC. This is meant to prevent the GC from exceeding it's expected
        // end time.
        let time_delta = IncrementalMarkingSchedule::get_time_since_last_concurrent_marking_update(
            (*this).incremental_marking_schedule,
        );
        if !time_delta.is_zero()
            && TimeDelta::in_milliseconds_f(&raw const time_delta)
                > TimeDelta::in_milliseconds_f(ESTIMATED_MARKING_TIME_STATIC.p())
                    * MARKING_SCHEDULE_RATIO_BEFORE_CONCURRENT_PRIORITY_INCREASE
        {
            let object_2 = (*this).concurrent_marking_handle.arrow();
            ((**(object_2 as *const *const JobHandleVtable)).update_priority)(
                object_2,
                TaskPriority::UserBlocking as u8,
            );
            (*this).concurrent_marking_priority_increased = true;
        }
    }
}
