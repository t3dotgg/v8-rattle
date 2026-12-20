// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/safepoint.cc, src/heap/safepoint.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_locker;
use crate::include::v8_platform::{BlockingType, Platform, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{UniquePtrTask, make_unique_4};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseGlobalSafepointScope, OptionalMoveBaseIsolateSafepointScope, optional_2,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_375_VALUE, source_location};
use crate::lib::vector::VectorPerClientSafepointData;
use crate::src::base::logging::{check, check_implies, cmp_eq_impl_i32, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::ThreadKind;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::collection_barrier::Construct;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{Call, Call_2, Heap, IgnoreLocalGCRequests, PerformHeapVerificationClosure};
use crate::src::heap::local_heap::{
    AtomicThreadState, LocalHeap, LocalHeapClosure, LocalHeapClosure_2, SetCurrentLocalHeapScope,
};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::TimedHistogramScope;
use crate::src::objects::visitors::RootVisitor;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

/// Used to bring all threads with heap access in an isolate to a safepoint such
/// that e.g. a garbage collection can be performed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepoint {
    pub barrier: IsolateSafepointBarrier,
    pub heap: *mut Heap,
    /// Mutex is used both for safepointing and adding/removing threads. A
    /// RecursiveMutex is needed since we need to support nested SafepointScopes.
    pub local_heaps_mutex: RecursiveMutex,
    pub local_heaps_head: *mut LocalHeap,
    pub active_safepoint_scopes: i32,
}

impl IsolateSafepoint {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RecursiveMutex::destroy(&raw mut (*this).local_heaps_mutex);
        IsolateSafepointBarrier::destroy(&raw mut (*this).barrier);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for IsolateSafepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IsolateSafepoint::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepointBarrier {
    pub mutex: Mutex,
    pub cv_resume: ConditionVariable,
    pub cv_stopped: ConditionVariable,
    pub armed: bool,
    pub stopped: usize,
}

impl IsolateSafepointBarrier {
    #[inline]
    pub unsafe fn is_armed(this: *mut Self) -> bool { (*this).armed }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).cv_resume);
        ConditionVariable::construct(&raw mut (*this).cv_stopped);
        (*this).armed = false;
        (*this).stopped = 0;
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncludeMainThread {
    Yes,
    No,
}

impl IsolateSafepoint {
    /// Iterate local heaps
    #[inline]
    pub unsafe fn iterate_local_heaps<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call_2,
    {
        let mut current = (*this).local_heaps_head;
        while !current.is_null() {
            <Callback as Call_2>::call(&raw const callback, current);
            current = (*current).next;
        }
    }
}

impl IsolateSafepointBarrier {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConditionVariable::destroy(&raw mut (*this).cv_stopped);
        ConditionVariable::destroy(&raw mut (*this).cv_resume);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

impl IsolateSafepoint {
    #[inline]
    pub unsafe fn add_local_heap(this: *mut Self, local_heap: *mut LocalHeap, callback: LocalHeapClosure) {
        // Safepoint holds this lock in order to stop threads from starting or
        // stopping.
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).local_heaps_mutex));
        // Additional code protected from safepoint
        LocalHeapClosure::call(&raw const callback);
        // Add list to doubly-linked list
        if !(*this).local_heaps_head.is_null() {
            (*(*this).local_heaps_head).prev = local_heap;
        }
        (*local_heap).prev = std::ptr::null_mut::<LocalHeap>();
        (*local_heap).next = (*this).local_heaps_head;
        (*this).local_heaps_head = local_heap;
    }

    #[inline]
    pub unsafe fn remove_local_heap(this: *mut Self, local_heap: *mut LocalHeap, callback: LocalHeapClosure_2) {
        let _guard = rt::scoped(LockGuard::<RecursiveMutex>::new(&raw mut (*this).local_heaps_mutex));
        // Additional code protected from safepoint
        LocalHeapClosure_2::call(&raw const callback);
        // Remove list from doubly-linked list
        if !(*local_heap).next.is_null() {
            (*(*local_heap).next).prev = (*local_heap).prev;
        }
        if !(*local_heap).prev.is_null() {
            (*(*local_heap).prev).next = (*local_heap).next;
        } else {
            (*this).local_heaps_head = (*local_heap).next;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepointScope {
    pub safepoint: *mut IsolateSafepoint,
}

impl rt::Destroy for IsolateSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateSafepointScope) { IsolateSafepointScope::destroy(this) }
}

/// Used for reaching a global safepoint, a safepoint across all client isolates
/// of the shared isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepoint {
    pub group: *mut IsolateGroup,
    /// RecursiveMutex is needed since we need to support nested
    /// GlobalSafepointScopes.
    pub clients_mutex: RecursiveMutex,
    pub clients_head: *mut Isolate,
    pub active_safepoint_scopes: i32,
}

impl GlobalSafepoint {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RecursiveMutex::destroy(&raw mut (*this).clients_mutex); }
}

impl Destroy<(), (), (), 0, 0, 0> for GlobalSafepoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GlobalSafepoint::destroy(this) }
}

impl GlobalSafepoint {
    #[inline]
    pub unsafe fn iterate_client_isolates<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        let mut current = (*this).clients_head;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                <Callback as Call>::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate;
        }
    }

    #[inline]
    pub unsafe fn iterate_shared_space_and_client_isolates<Callback: Copy>(this: *mut Self, callback: Callback)
    where
        Callback: Call,
    {
        let shared_isolate = Self::shared_space_isolate(this);
        <Callback as Call>::call(&raw const callback, shared_isolate);
        Self::iterate_client_isolates::<Callback>(this, callback);
    }

    #[inline]
    pub unsafe fn iterate_client_isolates_perform_heap_verification_closure(
        this: *mut Self,
        callback: PerformHeapVerificationClosure,
    ) {
        let mut current = (*this).clients_head;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
            }
            current = (*current).global_safepoint_next_client_isolate;
        }
    }

    #[inline]
    pub unsafe fn assert_active(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointScope {
    pub initiator: *mut Isolate,
}

impl rt::Destroy for GlobalSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalSafepointScope) { GlobalSafepointScope::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SafepointKind {
    Isolate,
    Global,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointForSharedSpaceIsolateTag {
    pub _empty: u8,
}

pub const GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE: GlobalSafepointForSharedSpaceIsolateTag =
    GlobalSafepointForSharedSpaceIsolateTag { _empty: 0 };

pub static GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE_STATIC: rt::Const<GlobalSafepointForSharedSpaceIsolateTag> =
    rt::Const::new(GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointScope {
    pub isolate_safepoint: optional_2<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>,
    pub global_safepoint: optional_2<GlobalSafepointScope, OptionalMoveBaseGlobalSafepointScope>,
}

impl SafepointScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<GlobalSafepointScope, OptionalMoveBaseGlobalSafepointScope>::destroy(
            &raw mut (*this).global_safepoint,
        );
        optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::destroy(
            &raw mut (*this).isolate_safepoint,
        );
    }
}

impl Destroy<(), (), (), 0, 0, 0> for SafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SafepointScope::destroy(this) }
}

impl rt::Destroy for SafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointScope) { SafepointScope::destroy(this) }
}

impl IsolateSafepoint {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        IsolateSafepointBarrier::construct(&raw mut (*this).barrier);
        (*this).heap = heap;
        RecursiveMutex::construct(&raw mut (*this).local_heaps_mutex);
        (*this).local_heaps_head = std::ptr::null_mut::<LocalHeap>();
        (*this).active_safepoint_scopes = 0;
    }
}

impl Construct<Heap> for IsolateSafepoint {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) { IsolateSafepoint::construct(this, heap) }
}

impl IsolateSafepoint {
    /// Methods for entering/leaving local safepoint scopes.
    pub unsafe fn enter_local_safepoint_scope(this: *mut Self) {
        // Safepoints need to be initiated on some main thread.
        Self::lock_mutex(this, Isolate::main_thread_local_heap(Self::isolate(this)));
        (*this).active_safepoint_scopes = (*this).active_safepoint_scopes.wrapping_add(1);
        if (*this).active_safepoint_scopes > 1 {
            return;
        }
        // Local safepoint can only be initiated on the isolate's main thread.
        let _timer = rt::scoped(TimedHistogramScope::new(
            Counters::gc_time_to_safepoint(Isolate::counters(Self::isolate(this))),
            std::ptr::null_mut::<Isolate>(),
            std::ptr::null_mut::<isize>(),
        ));
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer((*this).heap),
            ScopeId::TIME_TO_SAFEPOINT,
            ThreadKind::Main,
        ));
        IsolateSafepointBarrier::arm(&raw mut (*this).barrier);
        rt::object!(
            SmallVector<*mut LocalHeap, 4>,
            running_local_heaps = <SmallVector<*mut LocalHeap, 4>>::construct_5()
        );
        Self::set_safepoint_requested_flags(this, IncludeMainThread::No, running_local_heaps);
        IsolateSafepointBarrier::wait_until_running_threads_in_safepoint(&raw mut (*this).barrier, running_local_heaps);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerClientSafepointData {
    pub isolate: *mut Isolate,
    pub running: SmallVector<*mut LocalHeap, 4>,
}

impl PerClientSafepointData {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).isolate = (*p1).isolate;
        <SmallVector<*mut LocalHeap, 4>>::construct_move::<{ INLINE_SIZE_4 }, 32>(
            &raw mut (*this).running,
            &raw mut (*p1).running,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<*mut LocalHeap, 4>>::destroy(&raw mut (*this).running); }
}

impl ConstructCopy<*mut PerClientSafepointData, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PerClientSafepointData
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PerClientSafepointData::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for PerClientSafepointData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PerClientSafepointData::destroy(this) }
}

impl PerClientSafepointData {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        <SmallVector<*mut LocalHeap, 4>>::construct_5(&raw mut (*this).running);
    }

    #[inline]
    pub unsafe fn safepoint(this: *const Self) -> *mut IsolateSafepoint { Heap::safepoint(Self::heap(this)) }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { Isolate::heap((*this).isolate) }

    #[inline]
    pub unsafe fn running(this: *mut Self) -> *mut SmallVector<*mut LocalHeap, 4> { &raw mut (*this).running }

    #[inline]
    pub unsafe fn running_const(this: *const Self) -> *const SmallVector<*mut LocalHeap, 4> {
        &raw const (*this).running
    }
}

impl v8_locker::Construct<Isolate> for PerClientSafepointData {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) { PerClientSafepointData::construct(this, isolate) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointInterruptTask {
    pub base: CancelableTask,
    pub heap: *mut Heap,
}

impl GlobalSafepointInterruptTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        CancelableTask::construct(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_cancelable.vptr =
            &raw const GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap = heap;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        let local_heap = Heap::main_thread_local_heap((*this).heap);
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::from_local_heap(local_heap));
        LocalHeap::safepoint(local_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointInterruptTaskVtable {
    pub destroy: unsafe fn(*mut GlobalSafepointInterruptTask),
    pub delete: unsafe fn(*mut GlobalSafepointInterruptTask),
    pub run: unsafe fn(*mut GlobalSafepointInterruptTask),
    pub run_internal: unsafe fn(*mut GlobalSafepointInterruptTask),
}

pub static GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<GlobalSafepointInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalSafepointInterruptTaskVtable {
            destroy: GlobalSafepointInterruptTask::destroy,
            delete: |p0| unsafe {
                GlobalSafepointInterruptTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: GlobalSafepointInterruptTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GlobalSafepointInterruptTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                GlobalSafepointInterruptTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
                        as *mut GlobalSafepointInterruptTask,
                )
            },
            delete: |p0| unsafe {
                GlobalSafepointInterruptTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
                        as *mut GlobalSafepointInterruptTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl Construct<Heap> for GlobalSafepointInterruptTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut Heap) { GlobalSafepointInterruptTask::construct(this, heap) }
}

impl IsolateSafepoint {
    /// Methods for entering/leaving global safepoint scopes.
    pub unsafe fn initiate_global_safepoint_scope(
        this: *mut Self,
        initiator: *mut Isolate,
        client_data: *mut PerClientSafepointData,
    ) {
        GlobalSafepoint::assert_active(Isolate::global_safepoint(Self::isolate(this)));
        Self::lock_mutex(this, Isolate::main_thread_local_heap(initiator));
        (*this).active_safepoint_scopes = (*this).active_safepoint_scopes.wrapping_add(1);
        let _cmp = cmp_eq_impl_i32((*this).active_safepoint_scopes, 1);
        rt::check!(_cmp, v8_fatal, c"++active_safepoint_scopes_ == 1");
        IsolateSafepointBarrier::arm(&raw mut (*this).barrier);
        Self::set_safepoint_requested_flags(
            this,
            Self::should_include_main_thread(this, initiator),
            PerClientSafepointData::running(client_data),
        );
        if Self::isolate(this) != initiator {
            // An isolate might be waiting in the event loop. Post a task in order to
            // wake it up.
            TaskRunner::post_task(
                rt::scoped(Heap::get_foreground_task_runner(
                    Isolate::heap(Self::isolate(this)),
                    TaskPriority::UserBlocking,
                ))
                .0
                .arrow(),
                UniquePtrTask::from_unique_ptr_global_safepoint_interrupt_task(
                    &mut rt::scoped(make_unique_4::<Heap, GlobalSafepointInterruptTask>((*this).heap)).0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_375_VALUE.p() }),
            );
            // Request an interrupt in case of long-running code.
            StackGuard::request_global_safepoint(Isolate::stack_guard(Self::isolate(this)));
        }
    }

    pub unsafe fn should_include_main_thread(this: *mut Self, initiator: *mut Isolate) -> IncludeMainThread {
        let is_initiator = Self::isolate(this) == initiator;
        if is_initiator { IncludeMainThread::No } else { IncludeMainThread::Yes }
    }

    pub unsafe fn set_safepoint_requested_flags(
        this: *mut Self,
        include_main_thread: IncludeMainThread,
        running_local_heaps: *mut SmallVector<*mut LocalHeap, 4>,
    ) {
        // There needs to be at least one LocalHeap for the main thread.
        let mut local_heap = (*this).local_heaps_head;
        while !local_heap.is_null() {
            'next: {
                if LocalHeap::is_main_thread(local_heap) && matches!(include_main_thread, IncludeMainThread::No) {
                    break 'next;
                }
                let old_state = AtomicThreadState::set_safepoint_requested(&raw mut (*local_heap).state);
                if old_state.is_running() {
                    if (*V8_FLAGS.p()).safepoint_bump_qos_class.to_bool() {
                        LocalHeap::boost_priority(local_heap);
                    }
                    <SmallVector<*mut LocalHeap, 4>>::emplace_back(running_local_heaps, &raw mut local_heap);
                }
                check_implies!(
                    old_state.is_collection_requested(),
                    LocalHeap::is_main_thread(local_heap),
                    c"old_state.IsCollectionRequested() implies local_heap->is_main_thread()"
                );
                check!(!old_state.is_safepoint_requested(), c"!old_state.IsSafepointRequested()");
            }
            local_heap = (*local_heap).next;
        }
    }

    pub unsafe fn lock_mutex(this: *mut Self, local_heap: *mut LocalHeap) {
        if !RecursiveMutex::try_lock(&raw mut (*this).local_heaps_mutex) {
            // Safepoints are only used for GCs, so GC requests should be ignored by
            // default when parking for a safepoint.
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(LocalHeap::heap(local_heap)));
            LocalHeap::execute_while_parked::<LockMutexClosure>(local_heap, LockMutexClosure { this_: this });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockMutexClosure {
    pub this_: *mut IsolateSafepoint,
}

impl LockMutexClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { RecursiveMutex::lock(&raw mut (*(*this).this_).local_heaps_mutex); }
}

impl optimizing_compile_dispatcher::Call_2 for LockMutexClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { LockMutexClosure::call(this) }
}

impl IsolateSafepoint {
    pub unsafe fn leave_global_safepoint_scope(this: *mut Self, initiator: *mut Isolate) {
        (*this).active_safepoint_scopes = (*this).active_safepoint_scopes.wrapping_sub(1);
        let _cmp = cmp_eq_impl_i32((*this).active_safepoint_scopes, 0);
        rt::check!(_cmp, v8_fatal, c"--active_safepoint_scopes_ == 0");
        Self::clear_safepoint_requested_flags(this, Self::should_include_main_thread(this, initiator));
        IsolateSafepointBarrier::disarm(&raw mut (*this).barrier);
        RecursiveMutex::unlock(&raw mut (*this).local_heaps_mutex);
    }

    pub unsafe fn leave_local_safepoint_scope(this: *mut Self) {
        (*this).active_safepoint_scopes = (*this).active_safepoint_scopes.wrapping_sub(1);
        if (*this).active_safepoint_scopes == 0 {
            Self::clear_safepoint_requested_flags(this, IncludeMainThread::No);
            IsolateSafepointBarrier::disarm(&raw mut (*this).barrier);
        }
        RecursiveMutex::unlock(&raw mut (*this).local_heaps_mutex);
    }

    pub unsafe fn clear_safepoint_requested_flags(this: *mut Self, include_main_thread: IncludeMainThread) {
        let mut local_heap = (*this).local_heaps_head;
        while !local_heap.is_null() {
            'next: {
                if LocalHeap::is_main_thread(local_heap) && matches!(include_main_thread, IncludeMainThread::No) {
                    break 'next;
                }
                let old_state = AtomicThreadState::clear_safepoint_requested(&raw mut (*local_heap).state);
                check!(old_state.is_parked(), c"old_state.IsParked()");
                check!(old_state.is_safepoint_requested(), c"old_state.IsSafepointRequested()");
                check_implies!(
                    old_state.is_collection_requested(),
                    LocalHeap::is_main_thread(local_heap),
                    c"old_state.IsCollectionRequested() implies local_heap->is_main_thread()"
                );
            }
            local_heap = (*local_heap).next;
        }
    }

    /// Enter the safepoint from a running thread.
    pub unsafe fn wait_in_safepoint(this: *mut Self) {
        IsolateSafepointBarrier::wait_in_safepoint(&raw mut (*this).barrier);
    }

    /// Wait until unpark operation is safe again.
    pub unsafe fn wait_in_unpark(this: *mut Self) { IsolateSafepointBarrier::wait_in_unpark(&raw mut (*this).barrier); }

    /// Running thread reached a safepoint by parking itself.
    pub unsafe fn notify_park(this: *mut Self) { IsolateSafepointBarrier::notify_park(&raw mut (*this).barrier); }

    /// Blocks until all running threads reached a safepoint.
    pub unsafe fn wait_until_running_threads_in_safepoint(this: *mut Self, client_data: *const PerClientSafepointData) {
        IsolateSafepointBarrier::wait_until_running_threads_in_safepoint(
            &raw mut (*this).barrier,
            PerClientSafepointData::running_const(client_data),
        );
    }
}

impl IsolateSafepointBarrier {
    pub unsafe fn arm(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).armed = true;
        (*this).stopped = 0;
    }

    pub unsafe fn disarm(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        (*this).armed = false;
        (*this).stopped = 0;
        ConditionVariable::notify_all(&raw mut (*this).cv_resume);
    }

    pub unsafe fn wait_until_running_threads_in_safepoint(
        this: *mut Self,
        running_local_heaps: *const SmallVector<*mut LocalHeap, 4>,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let running_count = <SmallVector<*mut LocalHeap, 4>>::size(running_local_heaps);
        while (*this).stopped < running_count {
            ConditionVariable::wait(&raw mut (*this).cv_stopped, &raw mut (*this).mutex);
        }
        if (*V8_FLAGS.p()).safepoint_bump_qos_class.to_bool() {
            for running_local_heap in rt::values(
                <SmallVector<*mut LocalHeap, 4>>::begin_const(running_local_heaps),
                <SmallVector<*mut LocalHeap, 4>>::end_const(running_local_heaps),
            ) {
                LocalHeap::reset_priority(running_local_heap);
            }
        }
    }

    pub unsafe fn notify_park(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        check!(Self::is_armed(this), c"IsArmed()");
        (*this).stopped = (*this).stopped.wrapping_add(1);
        ConditionVariable::notify_one(&raw mut (*this).cv_stopped);
    }

    pub unsafe fn wait_in_safepoint(this: *mut Self) {
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(Platform::create_blocking_scope(object, BlockingType::WillBlock));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        check!(Self::is_armed(this), c"IsArmed()");
        (*this).stopped = (*this).stopped.wrapping_add(1);
        ConditionVariable::notify_one(&raw mut (*this).cv_stopped);
        while Self::is_armed(this) {
            ConditionVariable::wait(&raw mut (*this).cv_resume, &raw mut (*this).mutex);
        }
    }

    pub unsafe fn wait_in_unpark(this: *mut Self) {
        let object = V8::get_current_platform();
        let _scoped_blocking_call = rt::scoped(Platform::create_blocking_scope(object, BlockingType::WillBlock));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        while Self::is_armed(this) {
            ConditionVariable::wait(&raw mut (*this).cv_resume, &raw mut (*this).mutex);
        }
    }
}

impl IsolateSafepoint {
    /// Iterate handles in local heaps
    pub unsafe fn iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut current = (*this).local_heaps_head;
        while !current.is_null() {
            LocalHeap::iterate(current, visitor);
            current = (*current).next;
        }
    }

    pub unsafe fn assert_main_thread_is_only_thread(this: *mut Self) {}

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap) }

    /// This method ensures a safepoint for this Isolate but only if it can avoid a
    /// GC. This will always succeed without a shared heap but it might fail when a
    /// shared GC already locked this local_heaps_mutex.
    pub unsafe fn reach_safepoint_without_triggering_gc(
        ret: *mut optional_2<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>,
        this: *mut Self,
    ) {
        if Isolate::has_shared_space(Self::isolate(this)) {
            if RecursiveMutex::try_lock(&raw mut (*this).local_heaps_mutex) {
                // We only need this because enter_local_safepoint_scope() requires this. We
                // already hold the lock so no GC will happen.
                rt::object!(safepoint_scope = IsolateSafepointScope::construct((*this).heap));
                RecursiveMutex::unlock(&raw mut (*this).local_heaps_mutex);
                optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::construct_from_v(
                    ret,
                    safepoint_scope,
                );
            } else {
                *ret =
                    optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::from_nullopt_t(NULLOPT);
            }
        } else {
            // We only need this because enter_local_safepoint_scope() requires this.
            // Without a shared heap enter_local_safepoint_scope() will not trigger a GC.
            rt::object!(safepoint_scope = IsolateSafepointScope::construct((*this).heap));
            optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::construct_from_v(
                ret,
                safepoint_scope,
            );
        }
    }
}

impl IsolateSafepointScope {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).safepoint = Heap::safepoint(heap);
        IsolateSafepoint::enter_local_safepoint_scope((*this).safepoint);
    }

    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).safepoint = (*other).safepoint;
        (*other).safepoint = std::ptr::null_mut::<IsolateSafepoint>();
    }
}

impl ConstructCopy<*mut IsolateSafepointScope, 0, (), (), (), (), (), (), (), (), (), (), 0> for IsolateSafepointScope {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) { IsolateSafepointScope::construct_move(this, other) }
}

impl IsolateSafepointScope {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).safepoint.is_null() {
            IsolateSafepoint::leave_local_safepoint_scope((*this).safepoint);
        }
    }
}

impl Destroy<(), (), (), 0, 0, 0> for IsolateSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IsolateSafepointScope::destroy(this) }
}

impl GlobalSafepoint {
    pub unsafe fn construct(this: *mut Self, group: *mut IsolateGroup) {
        (*this).group = group;
        RecursiveMutex::construct(&raw mut (*this).clients_mutex);
        (*this).clients_head = std::ptr::null_mut::<Isolate>();
        (*this).active_safepoint_scopes = 0;
    }

    pub unsafe fn shared_space_isolate(this: *const Self) -> *mut Isolate {
        IsolateGroup::shared_space_isolate((*this).group)
    }

    pub unsafe fn append_client(this: *mut Self, client: *mut Isolate) {
        if !(*this).clients_head.is_null() {
            (*(*this).clients_head).global_safepoint_prev_client_isolate = client;
        }
        (*client).global_safepoint_prev_client_isolate = std::ptr::null_mut::<Isolate>();
        (*client).global_safepoint_next_client_isolate = (*this).clients_head;
        (*this).clients_head = client;
    }

    pub unsafe fn remove_client(this: *mut Self, client: *mut Isolate) {
        if !(*client).global_safepoint_next_client_isolate.is_null() {
            (*(*client).global_safepoint_next_client_isolate).global_safepoint_prev_client_isolate =
                (*client).global_safepoint_prev_client_isolate;
        }
        if !(*client).global_safepoint_prev_client_isolate.is_null() {
            (*(*client).global_safepoint_prev_client_isolate).global_safepoint_next_client_isolate =
                (*client).global_safepoint_next_client_isolate;
        } else {
            (*this).clients_head = (*client).global_safepoint_next_client_isolate;
        }
    }

    pub unsafe fn assert_no_clients_on_tear_down(this: *mut Self) {}

    pub unsafe fn enter_global_safepoint_scope(this: *mut Self, initiator: *mut Isolate) {
        // Safepoints need to be initiated on some main thread.
        if !RecursiveMutex::try_lock(&raw mut (*this).clients_mutex) {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Isolate::heap(initiator)));
            LocalHeap::execute_while_parked::<GlobalSafepointEnterGlobalSafepointScopeClosure>(
                Isolate::main_thread_local_heap(initiator),
                GlobalSafepointEnterGlobalSafepointScopeClosure { this_: this },
            );
        }
        (*this).active_safepoint_scopes = (*this).active_safepoint_scopes.wrapping_add(1);
        if (*this).active_safepoint_scopes > 1 {
            return;
        }
        let _timer = rt::scoped(TimedHistogramScope::new(
            Counters::gc_time_to_global_safepoint(Isolate::counters(initiator)),
            std::ptr::null_mut::<Isolate>(),
            std::ptr::null_mut::<isize>(),
        ));
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            Heap::tracer(Isolate::heap(initiator)),
            ScopeId::TIME_TO_GLOBAL_SAFEPOINT,
            ThreadKind::Main,
        ));
        rt::scoped!(VectorPerClientSafepointData, clients = VectorPerClientSafepointData::new());
        // Iterate all clients again to initiate the safepoint for all of them - even
        // if that means blocking.
        Self::iterate_shared_space_and_client_isolates::<GlobalSafepointEnterGlobalSafepointScopeClosure_2>(
            this,
            GlobalSafepointEnterGlobalSafepointScopeClosure_2 { clients: &raw mut clients, initiator },
        );
        // Now that safepoints were initiated for all clients, wait until all threads
        // of all clients reached a safepoint.
        for client in rt::each(
            VectorPerClientSafepointData::begin(&raw mut clients).__i,
            VectorPerClientSafepointData::end(&raw mut clients).__i,
        ) {
            IsolateSafepoint::wait_until_running_threads_in_safepoint(
                PerClientSafepointData::safepoint(client),
                client,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointEnterGlobalSafepointScopeClosure {
    pub this_: *mut GlobalSafepoint,
}

impl GlobalSafepointEnterGlobalSafepointScopeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { RecursiveMutex::lock(&raw mut (*(*this).this_).clients_mutex); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointEnterGlobalSafepointScopeClosure_2 {
    pub clients: *mut VectorPerClientSafepointData,
    pub initiator: *mut Isolate,
}

impl GlobalSafepointEnterGlobalSafepointScopeClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        VectorPerClientSafepointData::emplace_back_isolate_ptr_ref((*this).clients, client);
        IsolateSafepoint::initiate_global_safepoint_scope(
            Heap::safepoint(Isolate::heap(client)),
            (*this).initiator,
            VectorPerClientSafepointData::back((*this).clients),
        );
    }
}

impl optimizing_compile_dispatcher::Call_2 for GlobalSafepointEnterGlobalSafepointScopeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { GlobalSafepointEnterGlobalSafepointScopeClosure::call(this) }
}

impl Call for GlobalSafepointEnterGlobalSafepointScopeClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) {
        GlobalSafepointEnterGlobalSafepointScopeClosure_2::call(this, client)
    }
}

impl GlobalSafepoint {
    pub unsafe fn leave_global_safepoint_scope(this: *mut Self, initiator: *mut Isolate) {
        (*this).active_safepoint_scopes = (*this).active_safepoint_scopes.wrapping_sub(1);
        if (*this).active_safepoint_scopes == 0 {
            Self::iterate_shared_space_and_client_isolates::<LeaveGlobalSafepointScopeClosure>(
                this,
                LeaveGlobalSafepointScopeClosure { initiator },
            );
        }
        RecursiveMutex::unlock(&raw mut (*this).clients_mutex);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeaveGlobalSafepointScopeClosure {
    pub initiator: *mut Isolate,
}

impl LeaveGlobalSafepointScopeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        let client_heap = Isolate::heap(client);
        IsolateSafepoint::leave_global_safepoint_scope(Heap::safepoint(client_heap), (*this).initiator);
    }
}

impl Call for LeaveGlobalSafepointScopeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, client: *mut Isolate) { LeaveGlobalSafepointScopeClosure::call(this, client) }
}

impl GlobalSafepoint {
    pub unsafe fn is_requested_for_testing(this: *mut Self) -> bool {
        if !RecursiveMutex::try_lock(&raw mut (*this).clients_mutex) {
            return true;
        }
        RecursiveMutex::unlock(&raw mut (*this).clients_mutex);
        false
    }
}

impl GlobalSafepointScope {
    pub unsafe fn construct(this: *mut Self, initiator: *mut Isolate) {
        (*this).initiator = initiator;
        GlobalSafepoint::enter_global_safepoint_scope(Isolate::global_safepoint((*this).initiator), (*this).initiator);
    }

    pub unsafe fn destroy(this: *mut Self) {
        GlobalSafepoint::leave_global_safepoint_scope(Isolate::global_safepoint((*this).initiator), (*this).initiator);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for GlobalSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GlobalSafepointScope::destroy(this) }
}

impl SafepointScope {
    pub unsafe fn construct(this: *mut Self, mut initiator: *mut Isolate, kind: SafepointKind) {
        (*this).isolate_safepoint = optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::new();
        (*this).global_safepoint = optional_2::<GlobalSafepointScope, OptionalMoveBaseGlobalSafepointScope>::new();
        if matches!(kind, SafepointKind::Isolate) {
            optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::emplace_heap_ptr(
                &raw mut (*this).isolate_safepoint,
                &mut Isolate::heap(initiator),
            );
        } else {
            optional_2::<GlobalSafepointScope, OptionalMoveBaseGlobalSafepointScope>::emplace_isolate_ptr_ref(
                &raw mut (*this).global_safepoint,
                &raw mut initiator,
            );
        }
    }

    pub unsafe fn construct_global_safepoint_for_shared_space_isolate_tag(
        this: *mut Self,
        mut initiator: *mut Isolate,
        p2: GlobalSafepointForSharedSpaceIsolateTag,
    ) {
        (*this).isolate_safepoint = optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::new();
        (*this).global_safepoint = optional_2::<GlobalSafepointScope, OptionalMoveBaseGlobalSafepointScope>::new();
        if Isolate::is_shared_space_isolate(initiator) {
            optional_2::<GlobalSafepointScope, OptionalMoveBaseGlobalSafepointScope>::emplace_isolate_ptr_ref(
                &raw mut (*this).global_safepoint,
                &raw mut initiator,
            );
        } else {
            optional_2::<IsolateSafepointScope, OptionalMoveBaseIsolateSafepointScope>::emplace_heap_ptr(
                &raw mut (*this).isolate_safepoint,
                &mut Isolate::heap(initiator),
            );
        }
    }
}
