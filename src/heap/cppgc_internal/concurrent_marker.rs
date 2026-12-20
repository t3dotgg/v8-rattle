// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/concurrent-marker.cc, src/heap/cppgc-internal/concurrent-marker.h

use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{default_delete, make_unique, make_unique_7, unique_ptr};
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::base::incremental_marking_schedule::{ESTIMATED_MARKING_TIME_STATIC, IncrementalMarkingSchedule};
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, ConcurrentMarkingState, MarkingStateBase, drain_worklist_with_predicate_750,
    drain_worklist_with_predicate_750_2, drain_worklist_with_predicate_750_3, dynamically_trace_marked_object,
};
use crate::src::heap::cppgc_internal::marking_visitor::ConcurrentMarkingVisitor;
use crate::src::heap::cppgc_internal::marking_worklists::{EphemeronPairItem, MarkingWorklists};
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, InternalScope, ScopeContext, StatsCollector, TraceCategory,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerBase {
    pub vptr: *const rt::Table,
    pub heap: *mut HeapBase,
    pub marking_worklists: *mut MarkingWorklists,
    pub incremental_marking_schedule: *mut IncrementalMarkingSchedule,
    pub platform: *mut Platform,
    /// The job handle doubles as flag to denote concurrent marking was started.
    pub concurrent_marking_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub concurrently_marked_bytes: atomic<usize, AtomicBaseTrue<usize>>,
    pub concurrent_marking_priority_increased: bool,
}

impl ConcurrentMarkerBase {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut HeapBase { (*this).heap }

    #[inline]
    pub unsafe fn marking_worklists(this: *const Self) -> *mut MarkingWorklists { (*this).marking_worklists }

    #[inline]
    pub unsafe fn incremental_marking_schedule(this: *const Self) -> *mut IncrementalMarkingSchedule {
        (*this).incremental_marking_schedule
    }

    #[inline]
    pub unsafe fn concurrently_marked_bytes(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).concurrently_marked_bytes.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline(always)]
    pub unsafe fn create_concurrent_marking_visitor(
        this: *const Self,
        p1: *mut ConcurrentMarkingState,
    ) -> unique_ptr<Visitor, default_delete<Visitor>> {
        ((**(this as *const *const ConcurrentMarkerBaseVtable)).create_concurrent_marking_visitor)(this, p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerBaseVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkerBase),
    pub delete: unsafe fn(*mut ConcurrentMarkerBase),
    pub create_concurrent_marking_visitor: unsafe fn(
        *const ConcurrentMarkerBase,
        *mut ConcurrentMarkingState,
    ) -> unique_ptr<Visitor, default_delete<Visitor>>,
}

pub static CONCURRENT_MARKER_BASE_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkerBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkerBaseVtable {
            destroy: ConcurrentMarkerBase::destroy,
            delete: |p0| unsafe {
                ConcurrentMarkerBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            create_concurrent_marking_visitor: |p0, p1| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarker {
    pub base: ConcurrentMarkerBase,
}

impl ConcurrentMarker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConcurrentMarkerBase::destroy(this as *mut ConcurrentMarkerBase); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        incremental_marking_schedule: *mut IncrementalMarkingSchedule,
        platform: *mut Platform,
    ) {
        ConcurrentMarkerBase::construct(
            this as *mut ConcurrentMarkerBase,
            heap,
            marking_worklists,
            incremental_marking_schedule,
            platform,
        );
        (*this).base.vptr = rt::table!(CONCURRENT_MARKER_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarker),
    pub delete: unsafe fn(*mut ConcurrentMarker),
    pub create_concurrent_marking_visitor:
        unsafe fn(*const ConcurrentMarker, *mut ConcurrentMarkingState) -> unique_ptr<Visitor, default_delete<Visitor>>,
}

pub static CONCURRENT_MARKER_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentMarkerVtable {
        destroy: ConcurrentMarker::destroy,
        delete: |p0| unsafe {
            ConcurrentMarker::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        create_concurrent_marking_visitor: ConcurrentMarker::create_concurrent_marking_visitor,
    },
},));

pub const MARKING_SCHEDULE_RATIO_BEFORE_CONCURRENT_PRIORITY_INCREASE: f64 = 0.5;

#[cfg(not(feature = "libv8.so"))]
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
            JobDelegate::should_yield(job_delegate)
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

#[cfg(not(feature = "libv8.so"))]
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
            JobDelegate::should_yield(job_delegate)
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

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn drain_worklist_with_yielding<const N: u16, const SCOPE_ID: u32>(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut WorklistLocal<*mut HeapObjectHeader, N>,
    callback: impl Fn(*mut HeapObjectHeader) + Copy,
) -> bool {
    drain_worklist_with_predicate_750::<N>(
        move || -> bool {
            ConcurrentMarkerBase::add_concurrently_marked_bytes(
                concurrent_marker,
                BasicMarkingState::recently_marked_bytes(marking_state as *mut BasicMarkingState),
            );
            JobDelegate::should_yield(job_delegate)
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
            >::new(stats_collector, ConcurrentScopeId::from_raw(SCOPE_ID));
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn work_size_for_concurrent_marking(marking_worklists: *mut MarkingWorklists) -> usize {
    Worklist::<TraceDescriptor, 512>::size(MarkingWorklists::marking_worklist(marking_worklists))
        .wrapping_add(Worklist::<*mut HeapObjectHeader, 64>::size(MarkingWorklists::write_barrier_worklist(
            marking_worklists,
        )))
        .wrapping_add(Worklist::<*mut HeapObjectHeader, 16>::size(
            MarkingWorklists::previously_not_fully_constructed_worklist(marking_worklists),
        ))
}

/// Checks whether worklists' global pools hold any segment a concurrent marker
/// can steal. This is called before the concurrent marker holds any Locals, so
/// no need to check local segments.
pub unsafe fn has_work_for_concurrent_marking(marking_worklists: *mut MarkingWorklists) -> bool {
    !Worklist::<TraceDescriptor, 512>::is_empty(MarkingWorklists::marking_worklist(marking_worklists))
        || !Worklist::<*mut HeapObjectHeader, 64>::is_empty(MarkingWorklists::write_barrier_worklist(marking_worklists))
        || !Worklist::<*mut HeapObjectHeader, 16>::is_empty(
            MarkingWorklists::previously_not_fully_constructed_worklist(marking_worklists),
        )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask {
    pub base: JobTask,
    pub concurrent_marker: *mut ConcurrentMarkerBase,
}

impl ConcurrentMarkingTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ConcurrentMarkingTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ConcurrentMarkingTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTaskVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTask),
    pub delete: unsafe fn(*mut ConcurrentMarkingTask),
    pub run: unsafe fn(*mut ConcurrentMarkingTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ConcurrentMarkingTask, usize) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static CONCURRENT_MARKING_TASK_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingTaskVtable {
            destroy: ConcurrentMarkingTask::destroy,
            delete: |p0| unsafe {
                ConcurrentMarkingTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentMarkingTask::run,
            get_max_concurrency: ConcurrentMarkingTask::get_max_concurrency,
        },
    },));

impl ConcurrentMarkingTask {
    pub unsafe fn new(concurrent_marker: *mut ConcurrentMarkerBase) -> Self {
        let mut this = Self { base: JobTask::new(), concurrent_marker };
        this.base.vptr = rt::table!(CONCURRENT_MARKING_TASK_VTABLE);
        this
    }

    pub unsafe fn run(this: *mut Self, job_delegate: *mut JobDelegate) {
        let _stats_scope = rt::scoped(InternalScope::<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >::new(
            HeapBase::stats_collector(ConcurrentMarkerBase::heap((*this).concurrent_marker)),
            ConcurrentScopeId::ConcurrentMark,
        ));
        if !has_work_for_concurrent_marking(ConcurrentMarkerBase::marking_worklists((*this).concurrent_marker)) {
            return;
        }
        rt::object!(
            concurrent_marking_state = ConcurrentMarkingState::construct(
                ConcurrentMarkerBase::heap((*this).concurrent_marker),
                ConcurrentMarkerBase::marking_worklists((*this).concurrent_marker),
                Compactor::compaction_worklists(HeapBase::compactor(ConcurrentMarkerBase::heap(
                    (*this).concurrent_marker
                )))
            )
        );
        rt::scoped!(unique_ptr<Visitor, default_delete<Visitor>>, concurrent_marking_visitor = ConcurrentMarkerBase::create_concurrent_marking_visitor((*this).concurrent_marker, concurrent_marking_state));
        Self::process_worklists(this, job_delegate, concurrent_marking_state, concurrent_marking_visitor.deref());
        ConcurrentMarkerBase::add_concurrently_marked_bytes(
            (*this).concurrent_marker,
            BasicMarkingState::recently_marked_bytes(concurrent_marking_state as *mut BasicMarkingState),
        );
        BasicMarkingState::publish(concurrent_marking_state as *mut BasicMarkingState);
    }

    pub unsafe fn get_max_concurrency(this: *const Self, current_worker_count: usize) -> usize {
        work_size_for_concurrent_marking(ConcurrentMarkerBase::marking_worklists((*this).concurrent_marker))
            .wrapping_add(current_worker_count)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn process_worklists(
        this: *mut Self,
        job_delegate: *mut JobDelegate,
        concurrent_marking_state: *mut ConcurrentMarkingState,
        concurrent_marking_visitor: *mut Visitor,
    ) {
        let stats_collector = HeapBase::stats_collector(ConcurrentMarkerBase::heap((*this).concurrent_marker));
        loop {
            if !drain_worklist_with_yielding::<
                16,
                { ConcurrentScopeId::ConcurrentMarkProcessNotFullyconstructedWorklist as u32 },
            >(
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
            if !drain_worklist_with_yielding::<
                64,
                { ConcurrentScopeId::ConcurrentMarkProcessWriteBarrierWorklist as u32 },
            >(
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
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_worklists: *mut MarkingWorklists,
        incremental_marking_schedule: *mut IncrementalMarkingSchedule,
        platform: *mut Platform,
    ) {
        (*this).vptr = rt::table!(CONCURRENT_MARKER_BASE_VTABLE);
        (*this).heap = heap;
        (*this).marking_worklists = marking_worklists;
        (*this).incremental_marking_schedule = incremental_marking_schedule;
        (*this).platform = platform;
        (*this).concurrent_marking_handle =
            unique_ptr::<JobHandle, default_delete<JobHandle>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).concurrently_marked_bytes = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).concurrent_marking_priority_increased = false;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start(this: *mut Self) {
        unique_ptr::<JobHandle, default_delete<JobHandle>>::assign_move::<(), (), ()>(
            &raw mut (*this).concurrent_marking_handle,
            &mut rt::scoped(Platform::dyn_post_job(
                (*this).platform,
                TaskPriority::UserVisible,
                unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<
                    unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>,
                    ConcurrentMarkingTask,
                >(
                    &mut rt::scoped(make_unique::<
                        ConcurrentMarkingTask,
                        unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>,
                    >(ConcurrentMarkingTask::new(this)))
                    .0,
                ),
            ))
            .0,
        );
        IncrementalMarkingSchedule::notify_concurrent_marking_start((*this).incremental_marking_schedule);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns whether the job has been joined.
    pub unsafe fn join(this: *mut Self) -> bool {
        if !(*this).concurrent_marking_handle.to_bool()
            || !JobHandle::is_valid((*this).concurrent_marking_handle.arrow())
        {
            return false;
        }
        JobHandle::join((*this).concurrent_marking_handle.arrow());
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns whether the job has been cancelled.
    pub unsafe fn cancel(this: *mut Self) -> bool {
        if !(*this).concurrent_marking_handle.to_bool()
            || !JobHandle::is_valid((*this).concurrent_marking_handle.arrow())
        {
            return false;
        }
        JobHandle::cancel((*this).concurrent_marking_handle.arrow());
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_active(this: *const Self) -> bool {
        (*this).concurrent_marking_handle.to_bool() && JobHandle::is_valid((*this).concurrent_marking_handle.arrow())
    }

    pub unsafe fn add_concurrently_marked_bytes(this: *mut Self, marked_bytes: usize) {
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).concurrently_marked_bytes.base,
            marked_bytes,
            MEMORY_ORDER_RELAXED,
        );
        IncrementalMarkingSchedule::add_concurrently_marked_bytes(
            Self::incremental_marking_schedule(this),
            marked_bytes,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(CONCURRENT_MARKER_BASE_VTABLE);
        rt::check!(
            !(*this).concurrent_marking_handle.to_bool()
                || !JobHandle::is_valid((*this).concurrent_marking_handle.arrow()),
            v8_fatal,
            c"concurrent_marking_handle_ implies !concurrent_marking_handle_->IsValid()"
        );
        unique_ptr::<JobHandle, default_delete<JobHandle>>::destroy::<(), (), ()>(
            &raw mut (*this).concurrent_marking_handle,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn notify_incremental_mutator_step_completed(this: *mut Self) {
        if has_work_for_concurrent_marking((*this).marking_worklists) {
            // Notifies the scheduler that max concurrency might have increased.
            // This will adjust the number of markers if necessary.
            Self::increase_marking_priority_if_needed(this);
            JobHandle::notify_concurrency_increase((*this).concurrent_marking_handle.arrow());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn notify_of_work_if_needed(this: *mut Self, priority: TaskPriority) {
        if has_work_for_concurrent_marking((*this).marking_worklists) {
            JobHandle::dyn_update_priority((*this).concurrent_marking_handle.arrow(), priority);
            JobHandle::notify_concurrency_increase((*this).concurrent_marking_handle.arrow());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn increase_marking_priority_if_needed(this: *mut Self) {
        if !JobHandle::dyn_update_priority_enabled((*this).concurrent_marking_handle.arrow())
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
            JobHandle::dyn_update_priority((*this).concurrent_marking_handle.arrow(), TaskPriority::UserBlocking);
            (*this).concurrent_marking_priority_increased = true;
        }
    }
}

impl ConcurrentMarker {
    pub unsafe fn create_concurrent_marking_visitor(
        this: *const Self,
        marking_state: *mut ConcurrentMarkingState,
    ) -> unique_ptr<Visitor, default_delete<Visitor>> {
        unique_ptr::<Visitor, default_delete<Visitor>>::from_unique_ptr_concurrent_marking_visitor(
            &mut rt::scoped(make_unique_7::<HeapBase, *mut ConcurrentMarkingState, ConcurrentMarkingVisitor>(
                ConcurrentMarkerBase::heap(this as *const ConcurrentMarkerBase),
                marking_state,
            ))
            .0,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/concurrent_marker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
