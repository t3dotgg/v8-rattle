// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/concurrent-marker.cc, src/heap/cppgc-internal/concurrent-marker.h

use std::ptr;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::{JobDelegate, JobHandle, JobTask, TaskPriority};
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::src::base::logging::v8_fatal;
use crate::src::copies::lib::memory::make_unique_concurrent_marking_visitor;
use crate::src::heap::base::incremental_marking_schedule::{ESTIMATED_MARKING_TIME_STATIC, IncrementalMarkingSchedule};
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::{ConcurrentMarkingState, dynamically_trace_marked_object};
use crate::src::heap::cppgc_internal::marking_worklists::{EphemeronPairItem, MarkingWorklists};
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, InternalScope, ScopeContext, StatsCollector, TraceCategory,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerBase {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<HeapBase>,
    pub marking_worklists: Ptr<MarkingWorklists>,
    pub incremental_marking_schedule: Ptr<IncrementalMarkingSchedule>,
    pub platform: Ptr<Platform>,
    /// The job handle doubles as flag to denote concurrent marking was started.
    pub concurrent_marking_handle: unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub concurrently_marked_bytes: atomic<usize, __atomic_base<usize>>,
    pub concurrent_marking_priority_increased: bool,
}

impl ConcurrentMarkerBase {
    #[inline]
    pub unsafe fn heap(&self) -> Ptr<HeapBase> { self.heap }

    #[inline]
    pub unsafe fn marking_worklists(&self) -> Ptr<MarkingWorklists> { self.marking_worklists }

    #[inline]
    pub unsafe fn incremental_marking_schedule(&self) -> Ptr<IncrementalMarkingSchedule> {
        self.incremental_marking_schedule
    }

    #[inline]
    pub unsafe fn concurrently_marked_bytes(&self) -> usize {
        self.concurrently_marked_bytes.load(MEMORY_ORDER_RELAXED)
    }

    #[inline(always)]
    pub unsafe fn create_concurrent_marking_visitor(
        &self,
        p1: Ptr<ConcurrentMarkingState>,
    ) -> unique_ptr<Visitor, default_delete<Visitor>> {
        ((*self.p().cast::<Ptr<ConcurrentMarkerBaseVtable>>()).create_concurrent_marking_visitor)(
            self.p().raw(),
            p1.raw(),
        )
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
        type_info: ptr::null(),
        slots: ConcurrentMarkerBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            create_concurrent_marking_visitor: |p0, p1| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarker {
    pub base: ConcurrentMarkerBase,
}

rt::derives!(ConcurrentMarker, base: ConcurrentMarkerBase);

impl ConcurrentMarker {
    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentMarkerBase::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_worklists: Ptr<MarkingWorklists>,
        incremental_marking_schedule: Ptr<IncrementalMarkingSchedule>,
        platform: Ptr<Platform>,
    ) {
        ConcurrentMarkerBase::construct(self, heap, marking_worklists, incremental_marking_schedule, platform);
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_MARKER_VTABLE));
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
    type_info: ptr::null(),
    slots: ConcurrentMarkerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        create_concurrent_marking_visitor: |p0, p1| unsafe { (*p0).create_concurrent_marking_visitor(Ptr::new(p1)) },
    },
},));

pub const MARKING_SCHEDULE_RATIO_BEFORE_CONCURRENT_PRIORITY_INCREASE: f64 = 0.5;

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn drain_worklist_with_yielding<const SCOPE_ID: u32, T: Copy, const N: u16, U: Copy>(
    job_delegate: Ptr<JobDelegate>,
    stats_collector: Ptr<StatsCollector>,
    marking_state: Ptr<ConcurrentMarkingState>,
    concurrent_marker: Ptr<ConcurrentMarkerBase>,
    worklist_local: Ptr<WorklistLocal<T, N>>,
    callback: impl Fn(Ptr<U>) + Copy,
) -> bool
where
    Ptr<WorklistLocal<T, N>>:
        DrainWorklistWithPredicate<{ ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId, U, 750>,
{
    <Ptr<WorklistLocal<T, N>> as DrainWorklistWithPredicate<
        { ScopeContext::ConcurrentThread as u32 },
        ConcurrentScopeId,
        U,
        750,
    >>::drain_worklist_with_predicate(
        move || -> bool {
            concurrent_marker.add_concurrently_marked_bytes(marking_state.recently_marked_bytes());
            job_delegate.should_yield()
        },
        move |ret: Ptr<
            InternalScope<
                { TraceCategory::Disabled as u32 },
                { ScopeContext::ConcurrentThread as u32 },
                ConcurrentScopeId,
            >,
        >| {
            *ret.m() = InternalScope::new(stats_collector, ConcurrentScopeId::from_raw(SCOPE_ID));
        },
        worklist_local,
        callback,
    )
}

#[cfg(not(feature = "libv8.so"))]
pub trait DrainWorklistWithPredicate<const N: u32, T, U, const DEADLINE_CHECK_INTERVAL: usize>: Sized {
    unsafe fn drain_worklist_with_predicate(
        should_yield: impl Fn() -> bool + Copy,
        create_stats_scope: impl Fn(Ptr<InternalScope<{ TraceCategory::Disabled as u32 }, N, T>>) + Copy,
        worklist_local: Self,
        process_worklist_item: impl Fn(Ptr<U>) + Copy,
    ) -> bool;
}

pub unsafe fn work_size_for_concurrent_marking(marking_worklists: Ptr<MarkingWorklists>) -> usize {
    marking_worklists
        .marking_worklist()
        .size()
        .wrapping_add(marking_worklists.write_barrier_worklist().size())
        .wrapping_add(marking_worklists.previously_not_fully_constructed_worklist().size())
}

/// Checks whether worklists' global pools hold any segment a concurrent marker
/// can steal. This is called before the concurrent marker holds any Locals, so
/// no need to check local segments.
pub unsafe fn has_work_for_concurrent_marking(marking_worklists: Ptr<MarkingWorklists>) -> bool {
    !marking_worklists.marking_worklist().is_empty()
        || !marking_worklists.write_barrier_worklist().is_empty()
        || !marking_worklists.previously_not_fully_constructed_worklist().is_empty()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTask {
    pub base: JobTask,
    pub concurrent_marker: Ptr<ConcurrentMarkerBase>,
}

rt::derives!(ConcurrentMarkingTask, base: JobTask);

impl ConcurrentMarkingTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentMarkingTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { JobTask::destroy(self); }
}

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
        type_info: ptr::null(),
        slots: ConcurrentMarkingTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { (*p0).run(Ptr::new(p1)) },
            get_max_concurrency: |p0, p1| unsafe { (*p0).get_max_concurrency(p1) },
        },
    },));

impl ConcurrentMarkingTask {
    pub unsafe fn new(concurrent_marker: Ptr<ConcurrentMarkerBase>) -> Self {
        let mut this = Self { base: JobTask::new(), concurrent_marker };
        this.vptr = Ptr::new(rt::table!(CONCURRENT_MARKING_TASK_VTABLE));
        this
    }

    pub unsafe fn run(&self, job_delegate: Ptr<JobDelegate>) {
        let _stats_scope = rt::scoped(InternalScope::<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::ConcurrentThread as u32 },
            ConcurrentScopeId,
        >::new(
            self.concurrent_marker.heap().stats_collector(),
            ConcurrentScopeId::ConcurrentMark,
        ));
        if !has_work_for_concurrent_marking(self.concurrent_marker.marking_worklists()) {
            return;
        }
        rt::object!(
            concurrent_marking_state = ConcurrentMarkingState::construct(
                self.concurrent_marker.heap(),
                self.concurrent_marker.marking_worklists(),
                self.concurrent_marker.heap().compactor().compaction_worklists()
            )
        );
        rt::scoped!(unique_ptr<Visitor, default_delete<Visitor>>, concurrent_marking_visitor = self.concurrent_marker.create_concurrent_marking_visitor(concurrent_marking_state));
        self.process_worklists(job_delegate, concurrent_marking_state, concurrent_marking_visitor.deref());
        self.concurrent_marker.add_concurrently_marked_bytes(concurrent_marking_state.recently_marked_bytes());
        concurrent_marking_state.publish();
    }

    pub unsafe fn get_max_concurrency(&self, current_worker_count: usize) -> usize {
        work_size_for_concurrent_marking(self.concurrent_marker.marking_worklists()).wrapping_add(current_worker_count)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn process_worklists(
        &self,
        job_delegate: Ptr<JobDelegate>,
        concurrent_marking_state: Ptr<ConcurrentMarkingState>,
        concurrent_marking_visitor: Ptr<Visitor>,
    ) {
        let stats_collector = self.concurrent_marker.heap().stats_collector();
        loop {
            if !drain_worklist_with_yielding::<
                { ConcurrentScopeId::ConcurrentMarkProcessNotFullyconstructedWorklist as u32 },
                _,
                _,
                _,
            >(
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
            if !drain_worklist_with_yielding::<
                { ConcurrentScopeId::ConcurrentMarkProcessMarkingWorklist as u32 },
                _,
                _,
                _,
            >(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                self.concurrent_marker,
                concurrent_marking_state.marking_worklist(),
                move |item: Ptr<TraceDescriptor>| {
                    let header = HeapObjectHeader::from_object(item.base_object_payload);
                    // DCHECK(!header.is_in_construction<AccessMode::Atomic>());
                    // DCHECK(header.is_marked<AccessMode::Atomic>());
                    concurrent_marking_state.account_marked_bytes(header);
                    rt::known(item.callback)(concurrent_marking_visitor.raw(), item.base_object_payload.raw());
                },
            ) {
                return;
            }
            if !drain_worklist_with_yielding::<
                { ConcurrentScopeId::ConcurrentMarkProcessWriteBarrierWorklist as u32 },
                _,
                _,
                _,
            >(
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
            if !drain_worklist_with_yielding::<
                { ConcurrentScopeId::ConcurrentMarkProcessEphemeronWorklist as u32 },
                _,
                _,
                _,
            >(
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
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_worklists: Ptr<MarkingWorklists>,
        incremental_marking_schedule: Ptr<IncrementalMarkingSchedule>,
        platform: Ptr<Platform>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_MARKER_BASE_VTABLE));
        self.m().heap = heap;
        self.m().marking_worklists = marking_worklists;
        self.m().incremental_marking_schedule = incremental_marking_schedule;
        self.m().platform = platform;
        self.m().concurrent_marking_handle =
            unique_ptr::<JobHandle, default_delete<JobHandle>>::from_ptrrtcvoid(Ptr::null());
        self.m().concurrently_marked_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().concurrent_marking_priority_increased = false;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start(&self) {
        rt::dcheck!(!self.platform.is_null());
        self.concurrent_marking_handle.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                self.platform.dyn_post_job(
                    TaskPriority::UserVisible,
                    unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(make_unique::<
                            _,
                            unique_ptr<ConcurrentMarkingTask, default_delete<ConcurrentMarkingTask>>,
                        >(ConcurrentMarkingTask::new(self.p())))
                        .0,
                    )),
                ),
            )
            .0,
        ));
        self.incremental_marking_schedule.notify_concurrent_marking_start();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns whether the job has been joined.
    pub unsafe fn join(&self) -> bool {
        if !self.concurrent_marking_handle.to_bool() || !self.concurrent_marking_handle.is_valid() {
            return false;
        }
        self.concurrent_marking_handle.join();
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Returns whether the job has been cancelled.
    pub unsafe fn cancel(&self) -> bool {
        if !self.concurrent_marking_handle.to_bool() || !self.concurrent_marking_handle.is_valid() {
            return false;
        }
        self.concurrent_marking_handle.cancel();
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn is_active(&self) -> bool {
        self.concurrent_marking_handle.to_bool() && self.concurrent_marking_handle.is_valid()
    }

    pub unsafe fn add_concurrently_marked_bytes(&self, marked_bytes: usize) {
        self.concurrently_marked_bytes.fetch_add(marked_bytes, MEMORY_ORDER_RELAXED);
        self.incremental_marking_schedule().add_concurrently_marked_bytes(marked_bytes);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_MARKER_BASE_VTABLE));
        rt::check!(
            !self.concurrent_marking_handle.to_bool() || !self.concurrent_marking_handle.is_valid(),
            v8_fatal,
            c"concurrent_marking_handle_ implies !concurrent_marking_handle_->IsValid()"
        );
        self.concurrent_marking_handle.destroy::<(), (), (), ()>();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn notify_incremental_mutator_step_completed(&self) {
        // DCHECK(concurrent_marking_handle);
        if has_work_for_concurrent_marking(self.marking_worklists) {
            // Notifies the scheduler that max concurrency might have increased.
            // This will adjust the number of markers if necessary.
            self.increase_marking_priority_if_needed();
            self.concurrent_marking_handle.notify_concurrency_increase();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn notify_of_work_if_needed(&self, priority: TaskPriority) {
        if has_work_for_concurrent_marking(self.marking_worklists) {
            self.concurrent_marking_handle.dyn_update_priority(priority);
            self.concurrent_marking_handle.notify_concurrency_increase();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn increase_marking_priority_if_needed(&self) {
        if !self.concurrent_marking_handle.dyn_update_priority_enabled() || self.concurrent_marking_priority_increased {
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
            self.concurrent_marking_handle.dyn_update_priority(TaskPriority::UserBlocking);
            self.m().concurrent_marking_priority_increased = true;
        }
    }
}

impl ConcurrentMarker {
    pub unsafe fn create_concurrent_marking_visitor(
        &self,
        marking_state: Ptr<ConcurrentMarkingState>,
    ) -> unique_ptr<Visitor, default_delete<Visitor>> {
        unique_ptr::<Visitor, default_delete<Visitor>>::from_unique_ptr_concurrent_marking_visitor(Ptr::to(
            &mut rt::scoped(make_unique_concurrent_marking_visitor(self.heap(), marking_state)).0,
        ))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/concurrent_marker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
