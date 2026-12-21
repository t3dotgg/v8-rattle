// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/concurrent-marker.cc, src/heap/cppgc-internal/concurrent-marker.h
// What libv8.so has in another form than src/heap/cppgc_internal/concurrent_marker.rs, or alone.

use super::*;
use crate::include::cppgc::platform::PlatformVtable;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable};
use crate::src::heap::cppgc_internal::marking_state::{drain_worklist_with_predicate, drain_worklist_with_predicate_2};

pub unsafe fn drain_worklist_with_yielding(
    job_delegate: Ptr<JobDelegate>,
    stats_collector: Ptr<StatsCollector>,
    marking_state: Ptr<ConcurrentMarkingState>,
    concurrent_marker: Ptr<ConcurrentMarkerBase>,
    worklist_local: Ptr<WorklistLocal<EphemeronPairItem, 64>>,
    callback: impl Fn(Ptr<EphemeronPairItem>) + Copy,
) -> bool {
    drain_worklist_with_predicate::<750, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId, _, _>(
        move || -> bool {
            concurrent_marker.add_concurrently_marked_bytes(marking_state.recently_marked_bytes());
            ((*job_delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(job_delegate.raw())
        },
        move |ret: Ptr<
            InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >,
        >| {
            *ret.m() = InternalScope::new(stats_collector, ConcurrentScopeId::ConcurrentMarkProcessEphemeronWorklist);
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_yielding_concurrent_mark_process_marking_worklist(
    job_delegate: Ptr<JobDelegate>,
    stats_collector: Ptr<StatsCollector>,
    marking_state: Ptr<ConcurrentMarkingState>,
    concurrent_marker: Ptr<ConcurrentMarkerBase>,
    worklist_local: Ptr<WorklistLocal<TraceDescriptor, 512>>,
    callback: impl Fn(Ptr<TraceDescriptor>) + Copy,
) -> bool {
    drain_worklist_with_predicate::<750, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId, _, _>(
        move || -> bool {
            concurrent_marker.add_concurrently_marked_bytes(marking_state.recently_marked_bytes());
            ((*job_delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(job_delegate.raw())
        },
        move |ret: Ptr<
            InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >,
        >| {
            *ret.m() = InternalScope::new(stats_collector, ConcurrentScopeId::ConcurrentMarkProcessMarkingWorklist);
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_yielding_concurrent_mark_process_not_fullyconstructed_worklist(
    job_delegate: Ptr<JobDelegate>,
    stats_collector: Ptr<StatsCollector>,
    marking_state: Ptr<ConcurrentMarkingState>,
    concurrent_marker: Ptr<ConcurrentMarkerBase>,
    worklist_local: Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 16>>,
    callback: impl Fn(Ptr<HeapObjectHeader>) + Copy,
) -> bool {
    drain_worklist_with_predicate_2::<750, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId, _>(
        move || -> bool {
            concurrent_marker.add_concurrently_marked_bytes(marking_state.recently_marked_bytes());
            ((*job_delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(job_delegate.raw())
        },
        move |ret: Ptr<
            InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >,
        >| {
            *ret.m() = InternalScope::new(
                stats_collector,
                ConcurrentScopeId::ConcurrentMarkProcessNotFullyconstructedWorklist,
            );
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_yielding_concurrent_mark_process_write_barrier_worklist(
    job_delegate: Ptr<JobDelegate>,
    stats_collector: Ptr<StatsCollector>,
    marking_state: Ptr<ConcurrentMarkingState>,
    concurrent_marker: Ptr<ConcurrentMarkerBase>,
    worklist_local: Ptr<WorklistLocal<Ptr<HeapObjectHeader>, 64>>,
    callback: impl Fn(Ptr<HeapObjectHeader>) + Copy,
) -> bool {
    drain_worklist_with_predicate_2::<750, { ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId, _>(
        move || -> bool {
            concurrent_marker.add_concurrently_marked_bytes(marking_state.recently_marked_bytes());
            ((*job_delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(job_delegate.raw())
        },
        move |ret: Ptr<
            InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >,
        >| {
            *ret.m() =
                InternalScope::new(stats_collector, ConcurrentScopeId::ConcurrentMarkProcessWriteBarrierWorklist);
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

unsafe extern "C" fn concurrent_marking_task_vtable_destroy(p0: *mut ConcurrentMarkingTask) { (*p0).destroy() }

unsafe extern "C" fn concurrent_marking_task_vtable_delete(p0: *mut ConcurrentMarkingTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn concurrent_marking_task_vtable_run(p0: *mut ConcurrentMarkingTask, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn concurrent_marking_task_vtable_get_max_concurrency(
    p0: *const ConcurrentMarkingTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static CONCURRENT_MARKING_TASK_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentMarkingTaskVtable {
            destroy: concurrent_marking_task_vtable_destroy,
            delete: concurrent_marking_task_vtable_delete,
            run: concurrent_marking_task_vtable_run,
            get_max_concurrency: concurrent_marking_task_vtable_get_max_concurrency,
        },
    },));

impl ConcurrentMarkingTask {
    pub unsafe fn process_worklists(
        &self,
        job_delegate: Ptr<JobDelegate>,
        concurrent_marking_state: Ptr<ConcurrentMarkingState>,
        concurrent_marking_visitor: Ptr<Visitor>,
    ) {
        let stats_collector = self.concurrent_marker.heap().stats_collector();
        loop {
            if !drain_worklist_with_yielding_concurrent_mark_process_not_fullyconstructed_worklist(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                self.concurrent_marker,
                concurrent_marking_state.previously_not_fully_constructed_worklist(),
                move |header: Ptr<HeapObjectHeader>| {
                    concurrent_marking_state.account_marked_bytes(header);
                    dynamically_trace_marked_object::<{ AccessMode::Atomic as u8 }>(concurrent_marking_visitor, header);
                },
            ) {
                return;
            }
            if !drain_worklist_with_yielding_concurrent_mark_process_marking_worklist(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                self.concurrent_marker,
                concurrent_marking_state.marking_worklist(),
                move |item: Ptr<TraceDescriptor>| {
                    let header = HeapObjectHeader::from_object(item.base_object_payload);
                    concurrent_marking_state.account_marked_bytes(header);
                    rt::known(item.callback)(concurrent_marking_visitor.raw(), item.base_object_payload.raw());
                },
            ) {
                return;
            }
            if !drain_worklist_with_yielding_concurrent_mark_process_write_barrier_worklist(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                self.concurrent_marker,
                concurrent_marking_state.write_barrier_worklist(),
                move |header: Ptr<HeapObjectHeader>| {
                    concurrent_marking_state.account_marked_bytes(header);
                    dynamically_trace_marked_object::<{ AccessMode::Atomic as u8 }>(concurrent_marking_visitor, header);
                },
            ) {
                return;
            }
            if !drain_worklist_with_yielding(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                self.concurrent_marker,
                concurrent_marking_state.ephemeron_pairs_for_processing_worklist(),
                move |item: Ptr<EphemeronPairItem>| {
                    concurrent_marking_state.process_ephemeron(
                        item.key,
                        item.value,
                        item.value_desc,
                        concurrent_marking_visitor,
                    );
                },
            ) {
                return;
            }
            if concurrent_marking_state.marking_worklist().is_local_and_global_empty() {
                break;
            }
        }
    }
}

impl ConcurrentMarkerBase {
    pub unsafe fn start(&self) {
        self.concurrent_marking_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(rt::same_bytes::<_, unique_ptr<JobHandle, default_delete<JobHandle>>>(((*self
                .platform
                .cast::<Ptr<
                PlatformVtable,
            >>(
            ))
            .post_job)(
                self.platform.raw(),
                TaskPriority::UserVisible as u8,
                rt::same_bytes(unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>,
                    >(ConcurrentMarkingTask::new(self.p())))
                    .0,
                ))),
            )))
            .0,
        ));
        self.incremental_marking_schedule.notify_concurrent_marking_start();
    }

    /// Returns whether the job has been joined.
    pub unsafe fn join(&self) -> bool {
        if !self.concurrent_marking_handle.to_bool()
            || !{
                let object = self.concurrent_marking_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
        {
            return false;
        }
        let object = self.concurrent_marking_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        true
    }

    /// Returns whether the job has been cancelled.
    pub unsafe fn cancel(&self) -> bool {
        if !self.concurrent_marking_handle.to_bool()
            || !{
                let object = self.concurrent_marking_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
            }
        {
            return false;
        }
        let object = self.concurrent_marking_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).cancel)(object.raw());
        true
    }

    pub unsafe fn is_active(&self) -> bool {
        self.concurrent_marking_handle.to_bool() && {
            let object = self.concurrent_marking_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_MARKER_BASE_VTABLE));
        rt::check!(
            !self.concurrent_marking_handle.to_bool()
                || !{
                    let object = self.concurrent_marking_handle.arrow();
                    ((*object.cast::<Ptr<JobHandleVtable>>()).is_valid)(object.raw())
                },
            v8_fatal,
            c"concurrent_marking_handle_ implies !concurrent_marking_handle_->IsValid()"
        );
        self.concurrent_marking_handle.destroy::<(), (), (), ()>();
    }

    pub unsafe fn notify_incremental_mutator_step_completed(&self) {
        if has_work_for_concurrent_marking(self.marking_worklists) {
            // Notifies the scheduler that max concurrency might have increased.
            // This will adjust the number of markers if necessary.
            self.increase_marking_priority_if_needed();
            let object = self.concurrent_marking_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
        }
    }

    pub unsafe fn notify_of_work_if_needed(&self, priority: TaskPriority) {
        if has_work_for_concurrent_marking(self.marking_worklists) {
            let object = self.concurrent_marking_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).update_priority)(object.raw(), priority as u8);
            let object_2 = self.concurrent_marking_handle.arrow();
            ((*object_2.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object_2.raw());
        }
    }

    pub unsafe fn increase_marking_priority_if_needed(&self) {
        let object = self.concurrent_marking_handle.arrow();
        if !((*object.cast::<Ptr<JobHandleVtable>>()).update_priority_enabled)(object.raw())
            || self.concurrent_marking_priority_increased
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
        let time_delta = self.incremental_marking_schedule.get_time_since_last_concurrent_marking_update();
        if !time_delta.is_zero()
            && time_delta.in_milliseconds_f()
                > ESTIMATED_MARKING_TIME_STATIC.p().in_milliseconds_f()
                    * MARKING_SCHEDULE_RATIO_BEFORE_CONCURRENT_PRIORITY_INCREASE
        {
            let object_2 = self.concurrent_marking_handle.arrow();
            ((*object_2.cast::<Ptr<JobHandleVtable>>()).update_priority)(
                object_2.raw(),
                TaskPriority::UserBlocking as u8,
            );
            self.m().concurrent_marking_priority_increased = true;
        }
    }
}
