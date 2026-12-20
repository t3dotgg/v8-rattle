// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/concurrent-marker.cc, src/heap/cppgc-internal/concurrent-marker.h

use crate::include::cppgc::platform::{Platform, PlatformVtable};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_platform::{JobDelegate, JobDelegateVtable, JobHandle, JobHandleVtable, JobTask, TaskPriority};
use crate::lib::atomic::{AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_RELAXED};
use crate::lib::memory::{
    UniquePtrConcurrentMarkingTask, UniquePtrJobHandle, UniquePtrJobTask, UniquePtrVisitor, make_unique, make_unique_7,
};
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::base::incremental_marking_schedule::{ESTIMATED_MARKING_TIME_STATIC, IncrementalMarkingSchedule};
use crate::src::heap::base::worklist::{Worklist, WorklistLocal};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, ConcurrentMarkingState, MarkingStateBase, drain_worklist_with_predicate,
    drain_worklist_with_predicate_2, dynamically_trace_marked_object,
};
use crate::src::heap::cppgc_internal::marking_visitor::ConcurrentMarkingVisitor;
use crate::src::heap::cppgc_internal::marking_worklists::{EphemeronPairItem, MarkingWorklists};
use crate::src::heap::cppgc_internal::stats_collector::{
    ConcurrentScopeId, ScopeContext, StatsCollector, StatsCollectorInternalScope, StatsCollectorInternalScopeDisabled,
    StatsCollectorInternalScopeEnabled, TraceCategory,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerBase {
    pub vptr: *const rt::Table,
    pub heap: *mut HeapBase,
    pub marking_worklists: *mut MarkingWorklists,
    pub incremental_marking_schedule: *mut IncrementalMarkingSchedule,
    pub platform: *mut Platform,
    /// The job handle doubles as flag to denote concurrent marking was started.
    pub concurrent_marking_handle: UniquePtrJobHandle,
    pub concurrently_marked_bytes: AtomicUsize,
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
        AtomicBaseUsize::load(&raw const (*this).concurrently_marked_bytes.base.base, MEMORY_ORDER_RELAXED)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerBaseVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkerBase),
    pub delete: unsafe fn(*mut ConcurrentMarkerBase),
    pub create_concurrent_marking_visitor:
        unsafe fn(*const ConcurrentMarkerBase, *mut ConcurrentMarkingState) -> UniquePtrVisitor,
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
        (*this).base.vptr = &raw const CONCURRENT_MARKER_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarker),
    pub delete: unsafe fn(*mut ConcurrentMarker),
    pub create_concurrent_marking_visitor:
        unsafe fn(*const ConcurrentMarker, *mut ConcurrentMarkingState) -> UniquePtrVisitor,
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

pub unsafe fn drain_worklist_with_yielding<T: Copy, const N: u16, Callback: Copy, const SCOPE_ID: u32>(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut WorklistLocal<T, N>,
    callback: Callback,
) -> bool
where
    Callback: Call_2<T>,
{
    drain_worklist_with_predicate::<
        DrainWorklistWithYieldingClosure<SCOPE_ID, WorklistLocal<T, N>, Callback>,
        DrainWorklistWithYieldingClosure_2<SCOPE_ID, WorklistLocal<T, N>, Callback>,
        T,
        N,
        Callback,
        { ScopeContext::ConcurrentThread as u32 },
        ConcurrentScopeId,
        750,
    >(
        DrainWorklistWithYieldingClosure::<SCOPE_ID, WorklistLocal<T, N>, Callback> {
            concurrent_marker,
            marking_state,
            job_delegate,
            _of: std::marker::PhantomData,
        },
        DrainWorklistWithYieldingClosure_2::<SCOPE_ID, WorklistLocal<T, N>, Callback> {
            stats_collector,
            _of: std::marker::PhantomData,
        },
        worklist_local,
        callback,
    )
}

pub unsafe fn drain_worklist_with_yielding_2<const N: u16, Callback: Copy, const SCOPE_ID: u32>(
    job_delegate: *mut JobDelegate,
    stats_collector: *mut StatsCollector,
    marking_state: *mut ConcurrentMarkingState,
    concurrent_marker: *mut ConcurrentMarkerBase,
    worklist_local: *mut WorklistLocal<*mut HeapObjectHeader, N>,
    callback: Callback,
) -> bool
where
    Callback: Call,
{
    drain_worklist_with_predicate_2::<
        DrainWorklistWithYieldingClosure<SCOPE_ID, WorklistLocal<*mut HeapObjectHeader, N>, Callback>,
        DrainWorklistWithYieldingClosure_2<SCOPE_ID, WorklistLocal<*mut HeapObjectHeader, N>, Callback>,
        N,
        Callback,
        { ScopeContext::ConcurrentThread as u32 },
        ConcurrentScopeId,
        750,
    >(
        DrainWorklistWithYieldingClosure::<SCOPE_ID, WorklistLocal<*mut HeapObjectHeader, N>, Callback> {
            concurrent_marker,
            marking_state,
            job_delegate,
            _of: std::marker::PhantomData,
        },
        DrainWorklistWithYieldingClosure_2::<SCOPE_ID, WorklistLocal<*mut HeapObjectHeader, N>, Callback> {
            stats_collector,
            _of: std::marker::PhantomData,
        },
        worklist_local,
        callback,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYieldingClosure<const SCOPE_ID: u32, WorklistLocal, Callback> {
    pub concurrent_marker: *mut ConcurrentMarkerBase,
    pub marking_state: *mut ConcurrentMarkingState,
    pub job_delegate: *mut JobDelegate,
    pub _of: std::marker::PhantomData<(WorklistLocal, Callback)>,
}

impl<const SCOPE_ID: u32, T: Copy, const N: u16, Callback: Copy>
    DrainWorklistWithYieldingClosure<SCOPE_ID, WorklistLocal<T, N>, Callback>
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ConcurrentMarkerBase::add_concurrently_marked_bytes(
            (*this).concurrent_marker,
            BasicMarkingState::recently_marked_bytes((*this).marking_state as *mut BasicMarkingState),
        );
        ((**((*this).job_delegate as *const *const JobDelegateVtable)).should_yield)((*this).job_delegate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DrainWorklistWithYieldingClosure_2<const SCOPE_ID: u32, WorklistLocal, Callback> {
    pub stats_collector: *mut StatsCollector,
    pub _of: std::marker::PhantomData<(WorklistLocal, Callback)>,
}

impl<const SCOPE_ID: u32, T: Copy, const N: u16, Callback: Copy>
    DrainWorklistWithYieldingClosure_2<SCOPE_ID, WorklistLocal<T, N>, Callback>
{
    #[inline]
    pub unsafe fn call(ret: *mut StatsCollectorInternalScopeDisabled, this: *const Self) {
        *ret = StatsCollectorInternalScopeDisabled::new(
            (*this).stats_collector,
            ConcurrentScopeId::concurrent_scope_id(SCOPE_ID),
        );
    }
}

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessWriteBarrierWorklist = DrainWorklistWithYieldingClosure<
    { ConcurrentScopeId::ConcurrentMarkProcessWriteBarrierWorklist as u32 },
    WorklistLocal<*mut HeapObjectHeader, 64>,
    ConcurrentMarkingTaskProcessWorklistsClosure_4,
>;

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessEphemeronWorklist = DrainWorklistWithYieldingClosure<
    { ConcurrentScopeId::ConcurrentMarkProcessEphemeronWorklist as u32 },
    WorklistLocal<EphemeronPairItem, 64>,
    ConcurrentMarkingTaskProcessWorklistsClosure_2,
>;

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessMarkingWorklist = DrainWorklistWithYieldingClosure<
    { ConcurrentScopeId::ConcurrentMarkProcessMarkingWorklist as u32 },
    WorklistLocal<TraceDescriptor, 512>,
    ConcurrentMarkingTaskProcessWorklistsClosure,
>;

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessNotFullyconstructedWorklist =
    DrainWorklistWithYieldingClosure<
        { ConcurrentScopeId::ConcurrentMarkProcessNotFullyconstructedWorklist as u32 },
        WorklistLocal<*mut HeapObjectHeader, 16>,
        ConcurrentMarkingTaskProcessWorklistsClosure_3,
    >;

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self) -> bool;
}

impl<const SCOPE_ID: u32, T: Copy, const N: u16, Callback: Copy> Call_3
    for DrainWorklistWithYieldingClosure<SCOPE_ID, WorklistLocal<T, N>, Callback>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool {
        DrainWorklistWithYieldingClosure::<SCOPE_ID, WorklistLocal<T, N>, Callback>::call(this)
    }
}

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessEphemeronWorklist_2 = DrainWorklistWithYieldingClosure_2<
    { ConcurrentScopeId::ConcurrentMarkProcessEphemeronWorklist as u32 },
    WorklistLocal<EphemeronPairItem, 64>,
    ConcurrentMarkingTaskProcessWorklistsClosure_2,
>;

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessWriteBarrierWorklist_2 =
    DrainWorklistWithYieldingClosure_2<
        { ConcurrentScopeId::ConcurrentMarkProcessWriteBarrierWorklist as u32 },
        WorklistLocal<*mut HeapObjectHeader, 64>,
        ConcurrentMarkingTaskProcessWorklistsClosure_4,
    >;

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessMarkingWorklist_2 = DrainWorklistWithYieldingClosure_2<
    { ConcurrentScopeId::ConcurrentMarkProcessMarkingWorklist as u32 },
    WorklistLocal<TraceDescriptor, 512>,
    ConcurrentMarkingTaskProcessWorklistsClosure,
>;

pub type DrainWorklistWithYieldingClosureConcurrentMarkProcessNotFullyconstructedWorklist_2 =
    DrainWorklistWithYieldingClosure_2<
        { ConcurrentScopeId::ConcurrentMarkProcessNotFullyconstructedWorklist as u32 },
        WorklistLocal<*mut HeapObjectHeader, 16>,
        ConcurrentMarkingTaskProcessWorklistsClosure_3,
    >;

pub trait Call_4<const N: u32, T>: Sized {
    unsafe fn call(ret: *mut StatsCollectorInternalScope<{ TraceCategory::Disabled as u32 }, N, T>, this: *const Self);
}

impl<const SCOPE_ID: u32, T: Copy, const N: u16, Callback: Copy>
    Call_4<{ ScopeContext::ConcurrentThread as u32 }, ConcurrentScopeId>
    for DrainWorklistWithYieldingClosure_2<SCOPE_ID, WorklistLocal<T, N>, Callback>
{
    #[inline(always)]
    unsafe fn call(ret: *mut StatsCollectorInternalScopeDisabled, this: *const Self) {
        DrainWorklistWithYieldingClosure_2::<SCOPE_ID, WorklistLocal<T, N>, Callback>::call(ret, this)
    }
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JobTask::destroy(this as *mut JobTask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTaskVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingTask),
    pub delete: unsafe fn(*mut ConcurrentMarkingTask),
    pub run: unsafe fn(*mut ConcurrentMarkingTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe fn(*const ConcurrentMarkingTask, usize) -> usize,
}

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
        this.base.vptr = &raw const CONCURRENT_MARKING_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn run(this: *mut Self, job_delegate: *mut JobDelegate) {
        let _stats_scope = rt::scoped(StatsCollectorInternalScopeEnabled::new(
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
        rt::scoped!(
            UniquePtrVisitor,
            concurrent_marking_visitor = ((**((*this).concurrent_marker as *const *const ConcurrentMarkerBaseVtable))
                .create_concurrent_marking_visitor)(
                (*this).concurrent_marker, concurrent_marking_state
            )
        );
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

    pub unsafe fn process_worklists(
        this: *mut Self,
        job_delegate: *mut JobDelegate,
        concurrent_marking_state: *mut ConcurrentMarkingState,
        concurrent_marking_visitor: *mut Visitor,
    ) {
        let stats_collector = HeapBase::stats_collector(ConcurrentMarkerBase::heap((*this).concurrent_marker));
        loop {
            if !drain_worklist_with_yielding_2::<
                16,
                ConcurrentMarkingTaskProcessWorklistsClosure_3,
                { ConcurrentScopeId::ConcurrentMarkProcessNotFullyconstructedWorklist as u32 },
            >(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                BasicMarkingState::previously_not_fully_constructed_worklist(
                    concurrent_marking_state as *mut BasicMarkingState,
                ),
                ConcurrentMarkingTaskProcessWorklistsClosure_3 { concurrent_marking_state, concurrent_marking_visitor },
            ) {
                return;
            }
            if !drain_worklist_with_yielding::<
                TraceDescriptor,
                512,
                ConcurrentMarkingTaskProcessWorklistsClosure,
                { ConcurrentScopeId::ConcurrentMarkProcessMarkingWorklist as u32 },
            >(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                MarkingStateBase::marking_worklist(concurrent_marking_state as *mut MarkingStateBase),
                ConcurrentMarkingTaskProcessWorklistsClosure { concurrent_marking_state, concurrent_marking_visitor },
            ) {
                return;
            }
            if !drain_worklist_with_yielding_2::<
                64,
                ConcurrentMarkingTaskProcessWorklistsClosure_4,
                { ConcurrentScopeId::ConcurrentMarkProcessWriteBarrierWorklist as u32 },
            >(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                BasicMarkingState::write_barrier_worklist(concurrent_marking_state as *mut BasicMarkingState),
                ConcurrentMarkingTaskProcessWorklistsClosure_4 { concurrent_marking_state, concurrent_marking_visitor },
            ) {
                return;
            }
            if !drain_worklist_with_yielding::<
                EphemeronPairItem,
                64,
                ConcurrentMarkingTaskProcessWorklistsClosure_2,
                { ConcurrentScopeId::ConcurrentMarkProcessEphemeronWorklist as u32 },
            >(
                job_delegate,
                stats_collector,
                concurrent_marking_state,
                (*this).concurrent_marker,
                BasicMarkingState::ephemeron_pairs_for_processing_worklist(
                    concurrent_marking_state as *mut BasicMarkingState,
                ),
                ConcurrentMarkingTaskProcessWorklistsClosure_2 { concurrent_marking_state, concurrent_marking_visitor },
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTaskProcessWorklistsClosure_3 {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTaskProcessWorklistsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::account_marked_bytes((*this).concurrent_marking_state as *mut BasicMarkingState, header);
        dynamically_trace_marked_object::<{ AccessMode::Atomic as u8 }>((*this).concurrent_marking_visitor, header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTaskProcessWorklistsClosure {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTaskProcessWorklistsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const TraceDescriptor) {
        let header = HeapObjectHeader::from_object_2((*item).base_object_payload);
        BasicMarkingState::account_marked_bytes((*this).concurrent_marking_state as *mut BasicMarkingState, header);
        rt::known((*item).callback)((*this).concurrent_marking_visitor, (*item).base_object_payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTaskProcessWorklistsClosure_4 {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTaskProcessWorklistsClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        BasicMarkingState::account_marked_bytes((*this).concurrent_marking_state as *mut BasicMarkingState, header);
        dynamically_trace_marked_object::<{ AccessMode::Atomic as u8 }>((*this).concurrent_marking_visitor, header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingTaskProcessWorklistsClosure_2 {
    pub concurrent_marking_state: *mut ConcurrentMarkingState,
    pub concurrent_marking_visitor: *mut Visitor,
}

impl ConcurrentMarkingTaskProcessWorklistsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, item: *const EphemeronPairItem) {
        BasicMarkingState::process_ephemeron(
            (*this).concurrent_marking_state as *mut BasicMarkingState,
            (*item).key,
            (*item).value,
            (*item).value_desc,
            (*this).concurrent_marking_visitor,
        );
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, header: *mut HeapObjectHeader);
}

impl Call for ConcurrentMarkingTaskProcessWorklistsClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        ConcurrentMarkingTaskProcessWorklistsClosure_3::call(this, header)
    }
}

pub trait Call_2<T>: Sized {
    unsafe fn call(this: *const Self, item: *const T);
}

impl Call_2<TraceDescriptor> for ConcurrentMarkingTaskProcessWorklistsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, item: *const TraceDescriptor) {
        ConcurrentMarkingTaskProcessWorklistsClosure::call(this, item)
    }
}

impl Call for ConcurrentMarkingTaskProcessWorklistsClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, header: *mut HeapObjectHeader) {
        ConcurrentMarkingTaskProcessWorklistsClosure_4::call(this, header)
    }
}

impl Call_2<EphemeronPairItem> for ConcurrentMarkingTaskProcessWorklistsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, item: *const EphemeronPairItem) {
        ConcurrentMarkingTaskProcessWorklistsClosure_2::call(this, item)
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
        (*this).vptr = &raw const CONCURRENT_MARKER_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).marking_worklists = marking_worklists;
        (*this).incremental_marking_schedule = incremental_marking_schedule;
        (*this).platform = platform;
        (*this).concurrent_marking_handle = UniquePtrJobHandle::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        (*this).concurrently_marked_bytes = AtomicUsize::from_d(0);
        (*this).concurrent_marking_priority_increased = false;
    }

    pub unsafe fn start(this: *mut Self) {
        UniquePtrJobHandle::assign_move::<(), ()>(
            &raw mut (*this).concurrent_marking_handle,
            &mut rt::scoped(((**((*this).platform as *const *const PlatformVtable)).post_job)(
                (*this).platform,
                TaskPriority::UserVisible as u8,
                rt::same_bytes(UniquePtrJobTask::from_unique_ptr::<
                    UniquePtrConcurrentMarkingTask,
                    ConcurrentMarkingTask,
                >(
                    &mut rt::scoped(make_unique::<ConcurrentMarkingTask>(ConcurrentMarkingTask::new(this))).0,
                )),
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

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const CONCURRENT_MARKER_BASE_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(
            !(*this).concurrent_marking_handle.to_bool()
                || !{
                    let object = (*this).concurrent_marking_handle.arrow();
                    ((**(object as *const *const JobHandleVtable)).is_valid)(object)
                },
            v8_fatal,
            c"concurrent_marking_handle_ implies !concurrent_marking_handle_->IsValid()"
        );
        UniquePtrJobHandle::destroy::<(), (), ()>(&raw mut (*this).concurrent_marking_handle);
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

impl ConcurrentMarker {
    pub unsafe fn create_concurrent_marking_visitor(
        this: *const Self,
        marking_state: *mut ConcurrentMarkingState,
    ) -> UniquePtrVisitor {
        UniquePtrVisitor::from_unique_ptr_concurrent_marking_visitor(
            &mut rt::scoped(make_unique_7::<HeapBase, *mut ConcurrentMarkingState, ConcurrentMarkingVisitor>(
                ConcurrentMarkerBase::heap(this as *const ConcurrentMarkerBase),
                marking_state,
            ))
            .0,
        )
    }
}
