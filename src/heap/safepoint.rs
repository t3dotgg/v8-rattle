// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/safepoint.cc, src/heap/safepoint.h

use std::ptr;
use crate::include::v8_platform::{BlockingType, Task, TaskPriority, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalGlobalSafepointScope, OptionalIsolateSafepointScope};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_139_VALUE, source_location};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_implies, v8_fatal};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::ThreadKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::memory::make_unique_global_safepoint_interrupt_task;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::gc_tracer::{GCTracerScope, ScopeId};
use crate::src::heap::heap::{Heap, IgnoreLocalGCRequests};
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::logging::counters_scopes::TimedHistogramScope;
use crate::src::objects::visitors::RootVisitor;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId, src::heap::heap::HeapState};

/// Used to bring all threads with heap access in an isolate to a safepoint such
/// that e.g. a garbage collection can be performed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepoint {
    pub barrier: IsolateSafepointBarrier,
    pub heap: Ptr<Heap>,
    /// Mutex is used both for safepointing and adding/removing threads. A
    /// RecursiveMutex is needed since we need to support nested SafepointScopes.
    pub local_heaps_mutex: RecursiveMutex,
    pub local_heaps_head: Ptr<LocalHeap>,
    pub active_safepoint_scopes: i32,
}

impl IsolateSafepoint {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.local_heaps_mutex.destroy();
        self.barrier.destroy();
    }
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
    pub unsafe fn is_armed(&self) -> bool { self.armed }

    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.cv_resume.construct();
        self.cv_stopped.construct();
        self.m().armed = false;
        self.m().stopped = 0;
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
    pub unsafe fn iterate_local_heaps(&self, callback: impl Fn(Ptr<LocalHeap>) + Copy) {
        let mut current = self.local_heaps_head;
        while !current.is_null() {
            callback(current);
            current = current.next;
        }
    }
}

impl IsolateSafepointBarrier {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.cv_stopped.destroy();
        self.cv_resume.destroy();
        self.mutex.destroy();
    }
}

impl IsolateSafepoint {
    #[inline]
    pub unsafe fn add_local_heap(&self, local_heap: Ptr<LocalHeap>, callback: impl Fn() + Copy) {
        // Safepoint holds this lock in order to stop threads from starting or
        // stopping.
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.local_heaps_mutex.p()));
        // Additional code protected from safepoint
        callback();
        // Add list to doubly-linked list
        if !self.local_heaps_head.is_null() {
            self.local_heaps_head.m().prev = local_heap;
        }
        local_heap.m().prev = Ptr::null();
        local_heap.m().next = self.local_heaps_head;
        self.m().local_heaps_head = local_heap;
    }

    #[inline]
    pub unsafe fn remove_local_heap(&self, local_heap: Ptr<LocalHeap>, callback: impl Fn() + Copy) {
        let _guard = rt::scoped(RecursiveMutexGuard::new(self.local_heaps_mutex.p()));
        // Additional code protected from safepoint
        callback();
        // Remove list from doubly-linked list
        if !local_heap.next.is_null() {
            local_heap.next.m().prev = local_heap.prev;
        }
        if !local_heap.prev.is_null() {
            local_heap.prev.m().next = local_heap.next;
        } else {
            self.m().local_heaps_head = local_heap.next;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepointScope {
    pub safepoint: Ptr<IsolateSafepoint>,
}

impl rt::Destroy for IsolateSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateSafepointScope) { IsolateSafepointScope::destroy(&*this) }
}

/// Used for reaching a global safepoint, a safepoint across all client isolates
/// of the shared isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepoint {
    pub group: Ptr<IsolateGroup>,
    /// RecursiveMutex is needed since we need to support nested
    /// GlobalSafepointScopes.
    pub clients_mutex: RecursiveMutex,
    pub clients_head: Ptr<Isolate>,
    pub active_safepoint_scopes: i32,
}

impl GlobalSafepoint {
    #[inline]
    pub unsafe fn destroy(&self) { self.clients_mutex.destroy(); }

    #[inline]
    pub unsafe fn iterate_client_isolates(&self, callback: impl Fn(Ptr<Isolate>) + Copy) {
        let mut current = self.clients_head;
        while !current.is_null() {
            {
                // DCHECK(!current->is_shared_space_isolate());
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                callback(current);
            }
            current = current.global_safepoint_next_client_isolate;
        }
    }

    #[inline]
    pub unsafe fn iterate_shared_space_and_client_isolates(&self, callback: impl Fn(Ptr<Isolate>) + Copy) {
        let shared_isolate = self.shared_space_isolate();
        // DCHECK_NOT_NULL(shared_isolate);
        callback(shared_isolate);
        self.iterate_client_isolates(callback);
    }

    #[inline]
    pub unsafe fn iterate_client_isolates_2(&self, callback: impl Fn(Ptr<Isolate>) + Copy) {
        let mut current = self.clients_head;
        while !current.is_null() {
            {
                // DCHECK(!current->is_shared_space_isolate());
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
            }
            current = current.global_safepoint_next_client_isolate;
        }
    }

    #[inline]
    pub unsafe fn assert_active(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointScope {
    pub initiator: Ptr<Isolate>,
}

impl rt::Destroy for GlobalSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalSafepointScope) { GlobalSafepointScope::destroy(&*this) }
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
    pub isolate_safepoint: OptionalIsolateSafepointScope,
    pub global_safepoint: OptionalGlobalSafepointScope,
}

impl SafepointScope {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.global_safepoint.destroy();
        self.isolate_safepoint.destroy();
    }
}

impl rt::Destroy for SafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointScope) { SafepointScope::destroy(&*this) }
}

impl IsolateSafepoint {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.barrier.construct();
        self.m().heap = heap;
        self.local_heaps_mutex.construct();
        self.m().local_heaps_head = Ptr::null();
        self.m().active_safepoint_scopes = 0;
    }

    /// Methods for entering/leaving local safepoint scopes.
    pub unsafe fn enter_local_safepoint_scope(&self) {
        // Safepoints need to be initiated on some main thread.
        rt::dcheck!(LocalHeap::current().is_main_thread());
        // DCHECK(AllowGarbageCollection::is_allowed());
        self.lock_mutex(self.isolate().main_thread_local_heap());
        self.m().active_safepoint_scopes = self.active_safepoint_scopes.wrapping_add(1);
        if self.active_safepoint_scopes > 1 {
            return;
        }
        // Local safepoint can only be initiated on the isolate's main thread.
        rt::dcheck!(ThreadId::current().eq(self.isolate().thread_id()));
        let _timer = rt::scoped(TimedHistogramScope::new(
            self.isolate().counters().gc_time_to_safepoint(),
            Ptr::null(),
            Ptr::null(),
        ));
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::TIME_TO_SAFEPOINT);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::TIME_TO_SAFEPOINT);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            self.heap.tracer(),
            ScopeId::TIME_TO_SAFEPOINT,
            ThreadKind::Main,
        ));
        self.barrier.arm();
        rt::object!(
            SmallVector<Ptr<LocalHeap>, 4>,
            running_local_heaps = <SmallVector<Ptr<LocalHeap>, 4>>::construct()
        );
        self.set_safepoint_requested_flags(IncludeMainThread::No, running_local_heaps);
        self.barrier.wait_until_running_threads_in_safepoint(running_local_heaps);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerClientSafepointData {
    pub isolate: Ptr<Isolate>,
    pub running: SmallVector<Ptr<LocalHeap>, 4>,
}

impl PerClientSafepointData {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().isolate = other.isolate;
        self.running.construct_move::<{ INLINE_SIZE_4 }, 32>(other.running.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.running.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.running.construct();
    }

    #[inline]
    pub unsafe fn safepoint(&self) -> Ptr<IsolateSafepoint> { self.heap().safepoint() }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.isolate.heap_mut() }

    #[inline]
    pub unsafe fn running_mut(&self) -> Ptr<SmallVector<Ptr<LocalHeap>, 4>> { self.running.p() }

    #[inline]
    pub unsafe fn running(&self) -> Ptr<SmallVector<Ptr<LocalHeap>, 4>> { self.running.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointInterruptTask {
    pub base: CancelableTask,
    pub heap: Ptr<Heap>,
}

rt::derives!(GlobalSafepointInterruptTask, base: CancelableTask);

impl GlobalSafepointInterruptTask {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        CancelableTask::construct(self, heap.isolate());
        self.m().vptr = Ptr::new(rt::table!(GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE, 1));
        self.m().heap = heap;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<GlobalSafepointInterruptTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(&self) {
        let local_heap = self.heap.main_thread_local_heap();
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::from_local_heap(local_heap));
        local_heap.safepoint();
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

#[cfg(not(feature = "libv8.so"))]
pub static GLOBAL_SAFEPOINT_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<GlobalSafepointInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GlobalSafepointInterruptTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GlobalSafepointInterruptTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
                    .cast::<GlobalSafepointInterruptTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
                    .cast::<GlobalSafepointInterruptTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GlobalSafepointInterruptTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl IsolateSafepoint {
    /// Methods for entering/leaving global safepoint scopes.
    pub unsafe fn initiate_global_safepoint_scope(
        &self,
        initiator: Ptr<Isolate>,
        client_data: Ptr<PerClientSafepointData>,
    ) {
        self.isolate().global_safepoint().assert_active();
        self.lock_mutex(initiator.main_thread_local_heap());
        self.m().active_safepoint_scopes = self.active_safepoint_scopes.wrapping_add(1);
        let _cmp = self.active_safepoint_scopes == 1;
        rt::check!(_cmp, v8_fatal, c"++active_safepoint_scopes_ == 1");
        self.barrier.arm();
        self.set_safepoint_requested_flags(self.should_include_main_thread(initiator), client_data.running_mut());
        if self.isolate() != initiator {
            // An isolate might be waiting in the event loop. Post a task in order to
            // wake it up.
            rt::scoped(self.isolate().heap_mut().get_foreground_task_runner(TaskPriority::UserBlocking)).0.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_global_safepoint_interrupt_task(Ptr::to(
                    &mut rt::scoped(make_unique_global_safepoint_interrupt_task(self.heap)).0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
            );
            // Request an interrupt in case of long-running code.
            self.isolate().stack_guard().request_global_safepoint();
        }
    }

    pub unsafe fn should_include_main_thread(&self, initiator: Ptr<Isolate>) -> IncludeMainThread {
        let is_initiator = self.isolate() == initiator;
        if is_initiator { IncludeMainThread::No } else { IncludeMainThread::Yes }
    }

    pub unsafe fn set_safepoint_requested_flags(
        &self,
        include_main_thread: IncludeMainThread,
        running_local_heaps: Ptr<SmallVector<Ptr<LocalHeap>, 4>>,
    ) {
        // There needs to be at least one LocalHeap for the main thread.
        rt::dcheck!(!self.local_heaps_head.is_null());
        // DCHECK(running_local_heaps.empty());
        let mut local_heap = self.local_heaps_head;
        while !local_heap.is_null() {
            'next: {
                if local_heap.is_main_thread() && matches!(include_main_thread, IncludeMainThread::No) {
                    break 'next;
                }
                let old_state = local_heap.state.set_safepoint_requested();
                if old_state.is_running() {
                    if V8_FLAGS.safepoint_bump_qos_class.to_value() {
                        local_heap.boost_priority();
                    }
                    running_local_heaps.emplace_back(local_heap.p());
                }
                check_implies!(
                    old_state.is_collection_requested(),
                    local_heap.is_main_thread(),
                    c"old_state.IsCollectionRequested() implies local_heap->is_main_thread()"
                );
                check!(!old_state.is_safepoint_requested(), c"!old_state.IsSafepointRequested()");
            }
            local_heap = local_heap.next;
        }
    }

    pub unsafe fn lock_mutex(&self, local_heap: Ptr<LocalHeap>) {
        if !self.local_heaps_mutex.try_lock() {
            // Safepoints are only used for GCs, so GC requests should be ignored by
            // default when parking for a safepoint.
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(local_heap.heap()));
            local_heap.execute_while_parked(LockMutexClosure { this_: self.p() });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockMutexClosure {
    pub this_: Ptr<IsolateSafepoint>,
}

impl LockMutexClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.local_heaps_mutex.lock(); }
}

impl IsolateSafepoint {
    pub unsafe fn leave_global_safepoint_scope(&self, initiator: Ptr<Isolate>) {
        self.m().active_safepoint_scopes = self.active_safepoint_scopes.wrapping_sub(1);
        let _cmp = self.active_safepoint_scopes == 0;
        rt::check!(_cmp, v8_fatal, c"--active_safepoint_scopes_ == 0");
        self.clear_safepoint_requested_flags(self.should_include_main_thread(initiator));
        self.barrier.disarm();
        self.local_heaps_mutex.unlock();
    }

    pub unsafe fn leave_local_safepoint_scope(&self) {
        rt::dcheck!(self.active_safepoint_scopes > 0);
        self.m().active_safepoint_scopes = self.active_safepoint_scopes.wrapping_sub(1);
        if self.active_safepoint_scopes == 0 {
            self.clear_safepoint_requested_flags(IncludeMainThread::No);
            self.barrier.disarm();
        }
        self.local_heaps_mutex.unlock();
    }

    pub unsafe fn clear_safepoint_requested_flags(&self, include_main_thread: IncludeMainThread) {
        let mut local_heap = self.local_heaps_head;
        while !local_heap.is_null() {
            'next: {
                if local_heap.is_main_thread() && matches!(include_main_thread, IncludeMainThread::No) {
                    break 'next;
                }
                let old_state = local_heap.state.clear_safepoint_requested();
                check!(old_state.is_parked(), c"old_state.IsParked()");
                check!(old_state.is_safepoint_requested(), c"old_state.IsSafepointRequested()");
                check_implies!(
                    old_state.is_collection_requested(),
                    local_heap.is_main_thread(),
                    c"old_state.IsCollectionRequested() implies local_heap->is_main_thread()"
                );
            }
            local_heap = local_heap.next;
        }
    }

    /// Enter the safepoint from a running thread.
    pub unsafe fn wait_in_safepoint(&self) { self.barrier.wait_in_safepoint(); }

    /// Wait until unpark operation is safe again.
    pub unsafe fn wait_in_unpark(&self) { self.barrier.wait_in_unpark(); }

    /// Running thread reached a safepoint by parking itself.
    pub unsafe fn notify_park(&self) { self.barrier.notify_park(); }

    /// Blocks until all running threads reached a safepoint.
    pub unsafe fn wait_until_running_threads_in_safepoint(&self, client_data: Ptr<PerClientSafepointData>) {
        self.barrier.wait_until_running_threads_in_safepoint(client_data.running());
    }
}

impl IsolateSafepointBarrier {
    pub unsafe fn arm(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(!self.is_armed());
        self.m().armed = true;
        self.m().stopped = 0;
    }

    pub unsafe fn disarm(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(self.is_armed());
        self.m().armed = false;
        self.m().stopped = 0;
        self.cv_resume.notify_all();
    }

    pub unsafe fn wait_until_running_threads_in_safepoint(
        &self,
        running_local_heaps: Ptr<SmallVector<Ptr<LocalHeap>, 4>>,
    ) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(self.is_armed());
        let running_count = running_local_heaps.size();
        while self.stopped < running_count {
            self.cv_stopped.wait(self.mutex.p());
        }
        if V8_FLAGS.safepoint_bump_qos_class.to_value() {
            for running_local_heap in rt::values(running_local_heaps.begin(), running_local_heaps.end()) {
                running_local_heap.reset_priority();
            }
        }
        rt::dcheck!(self.stopped == running_count);
    }

    pub unsafe fn notify_park(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        check!(self.is_armed(), c"IsArmed()");
        self.m().stopped = self.stopped.wrapping_add(1);
        self.cv_stopped.notify_one();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wait_in_safepoint(&self) {
        let _scoped_blocking_call =
            rt::scoped(V8::get_current_platform().create_blocking_scope(BlockingType::WillBlock));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        check!(self.is_armed(), c"IsArmed()");
        self.m().stopped = self.stopped.wrapping_add(1);
        self.cv_stopped.notify_one();
        while self.is_armed() {
            self.cv_resume.wait(self.mutex.p());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn wait_in_unpark(&self) {
        let _scoped_blocking_call =
            rt::scoped(V8::get_current_platform().create_blocking_scope(BlockingType::WillBlock));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        while self.is_armed() {
            self.cv_resume.wait(self.mutex.p());
        }
    }
}

impl IsolateSafepoint {
    /// Iterate handles in local heaps
    pub unsafe fn iterate(&self, visitor: Ptr<RootVisitor>) {
        let mut current = self.local_heaps_head;
        while !current.is_null() {
            current.iterate(visitor);
            current = current.next;
        }
    }

    // DCHECK_EQ(local_heaps_head, heap->main_thread_local_heap());
    // DCHECK_NULL(heap->main_thread_local_heap()->next);
    pub unsafe fn assert_main_thread_is_only_thread(&self) {}

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.heap.isolate() }

    /// This method ensures a safepoint for this Isolate but only if it can avoid a
    /// GC. This will always succeed without a shared heap but it might fail when a
    /// shared GC already locked this local_heaps_mutex.
    pub unsafe fn reach_safepoint_without_triggering_gc(&self, ret: Ptr<OptionalIsolateSafepointScope>) {
        if self.isolate().has_shared_space() {
            if self.local_heaps_mutex.try_lock() {
                // We only need this because enter_local_safepoint_scope() requires this. We
                // already hold the lock so no GC will happen.
                rt::object!(safepoint_scope = IsolateSafepointScope::construct(self.heap));
                // DCHECK_EQ(local_gc_count, heap->gc_count());
                // DCHECK_EQ(shared_gc_count, isolate()->shared_space_isolate()->heap()->gc_count());
                self.local_heaps_mutex.unlock();
                ret.construct_from_value(safepoint_scope);
            } else {
                *ret.m() = OptionalIsolateSafepointScope::from_nullopt_t(NULLOPT);
            }
        } else {
            // We only need this because enter_local_safepoint_scope() requires this.
            // Without a shared heap enter_local_safepoint_scope() will not trigger a GC.
            rt::object!(safepoint_scope = IsolateSafepointScope::construct(self.heap));
            // DCHECK_EQ(gc_count, heap->gc_count());
            ret.construct_from_value(safepoint_scope);
        }
    }
}

impl IsolateSafepointScope {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().safepoint = heap.safepoint();
        self.safepoint.enter_local_safepoint_scope();
    }

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().safepoint = other.safepoint;
        other.m().safepoint = Ptr::null();
    }

    pub unsafe fn destroy(&self) {
        if !self.safepoint.is_null() {
            self.safepoint.leave_local_safepoint_scope();
        }
    }
}

impl GlobalSafepoint {
    pub unsafe fn construct(&self, group: Ptr<IsolateGroup>) {
        self.m().group = group;
        self.clients_mutex.construct();
        self.m().clients_head = Ptr::null();
        self.m().active_safepoint_scopes = 0;
    }

    pub unsafe fn shared_space_isolate(&self) -> Ptr<Isolate> { self.group.shared_space_isolate() }

    pub unsafe fn append_client(&self, client: Ptr<Isolate>) {
        rt::dcheck!(client.global_safepoint_prev_client_isolate.is_null());
        rt::dcheck!(client.global_safepoint_next_client_isolate.is_null());
        rt::dcheck!(self.clients_head != client);
        if !self.clients_head.is_null() {
            self.clients_head.m().global_safepoint_prev_client_isolate = client;
        }
        client.m().global_safepoint_prev_client_isolate = Ptr::null();
        client.m().global_safepoint_next_client_isolate = self.clients_head;
        self.m().clients_head = client;
    }

    pub unsafe fn remove_client(&self, client: Ptr<Isolate>) {
        rt::dcheck!(matches!(client.heap_mut().gc_state(), HeapState::TEAR_DOWN));
        if !client.global_safepoint_next_client_isolate.is_null() {
            client.global_safepoint_next_client_isolate.m().global_safepoint_prev_client_isolate =
                client.global_safepoint_prev_client_isolate;
        }
        if !client.global_safepoint_prev_client_isolate.is_null() {
            client.global_safepoint_prev_client_isolate.m().global_safepoint_next_client_isolate =
                client.global_safepoint_next_client_isolate;
        } else {
            rt::dcheck!(self.clients_head == client);
            self.m().clients_head = client.global_safepoint_next_client_isolate;
        }
    }

    // DCHECK_NULL(clients_head);
    pub unsafe fn assert_no_clients_on_tear_down(&self) {}

    pub unsafe fn enter_global_safepoint_scope(&self, initiator: Ptr<Isolate>) {
        // Safepoints need to be initiated on some main thread.
        rt::dcheck!(LocalHeap::current().is_main_thread());
        if !self.clients_mutex.try_lock() {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(initiator.heap_mut()));
            initiator
                .main_thread_local_heap()
                .execute_while_parked(EnterGlobalSafepointScopeClosure { this_: self.p() });
        }
        self.m().active_safepoint_scopes = self.active_safepoint_scopes.wrapping_add(1);
        if self.active_safepoint_scopes > 1 {
            return;
        }
        let _timer = rt::scoped(TimedHistogramScope::new(
            initiator.counters().gc_time_to_global_safepoint(),
            Ptr::null(),
            Ptr::null(),
        ));
        rt::dcheck!(ScopeId::MC_SWEEP != ScopeId::TIME_TO_GLOBAL_SAFEPOINT);
        rt::dcheck!(ScopeId::MC_BACKGROUND_SWEEPING != ScopeId::TIME_TO_GLOBAL_SAFEPOINT);
        let _gc_tracer_scope = rt::scoped(GCTracerScope::with_thread_kind(
            initiator.heap_mut().tracer(),
            ScopeId::TIME_TO_GLOBAL_SAFEPOINT,
            ThreadKind::Main,
        ));
        rt::scoped!(vector<PerClientSafepointData, allocator<PerClientSafepointData>>, clients = vector::<PerClientSafepointData, allocator<PerClientSafepointData>>::new());
        // Iterate all clients again to initiate the safepoint for all of them - even
        // if that means blocking.
        self.iterate_shared_space_and_client_isolates({
            let clients = clients.p();
            move |client: Ptr<Isolate>| {
                clients.emplace_back_per_client_safepoint_data(client);
                client.heap_mut().safepoint().initiate_global_safepoint_scope(initiator, clients.back_mut());
            }
        });
        // Now that safepoints were initiated for all clients, wait until all threads
        // of all clients reached a safepoint.
        for client in rt::each(clients.begin_mut().__i, clients.end_mut().__i) {
            client.safepoint().wait_until_running_threads_in_safepoint(client);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnterGlobalSafepointScopeClosure {
    pub this_: Ptr<GlobalSafepoint>,
}

impl EnterGlobalSafepointScopeClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.clients_mutex.lock(); }
}

impl GlobalSafepoint {
    pub unsafe fn leave_global_safepoint_scope(&self, initiator: Ptr<Isolate>) {
        rt::dcheck!(self.active_safepoint_scopes > 0);
        self.m().active_safepoint_scopes = self.active_safepoint_scopes.wrapping_sub(1);
        if self.active_safepoint_scopes == 0 {
            self.iterate_shared_space_and_client_isolates(move |client: Ptr<Isolate>| {
                let client_heap = client.heap_mut();
                client_heap.safepoint().leave_global_safepoint_scope(initiator);
            });
        }
        self.clients_mutex.unlock();
    }

    pub unsafe fn is_requested_for_testing(&self) -> bool {
        if !self.clients_mutex.try_lock() {
            return true;
        }
        self.clients_mutex.unlock();
        false
    }
}

impl GlobalSafepointScope {
    pub unsafe fn construct(&self, initiator: Ptr<Isolate>) {
        self.m().initiator = initiator;
        self.initiator.global_safepoint().enter_global_safepoint_scope(self.initiator);
    }

    pub unsafe fn destroy(&self) { self.initiator.global_safepoint().leave_global_safepoint_scope(self.initiator); }
}

impl SafepointScope {
    pub unsafe fn construct(&self, mut initiator: Ptr<Isolate>, kind: SafepointKind) {
        self.m().isolate_safepoint = OptionalIsolateSafepointScope::new();
        self.m().global_safepoint = OptionalGlobalSafepointScope::new();
        if matches!(kind, SafepointKind::Isolate) {
            self.isolate_safepoint.emplace_with_arg_2::<Ptr<Heap>, Ptr<Heap>>(Ptr::to(&mut initiator.heap_mut()));
        } else {
            rt::dcheck!(matches!(kind, SafepointKind::Global));
            self.global_safepoint.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(initiator.p());
        }
    }

    pub unsafe fn construct_global_safepoint_for_shared_space_isolate_tag(
        &self,
        mut initiator: Ptr<Isolate>,
        p2: GlobalSafepointForSharedSpaceIsolateTag,
    ) {
        self.m().isolate_safepoint = OptionalIsolateSafepointScope::new();
        self.m().global_safepoint = OptionalGlobalSafepointScope::new();
        if initiator.is_shared_space_isolate() {
            self.global_safepoint.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(initiator.p());
        } else {
            self.isolate_safepoint.emplace_with_arg_2::<Ptr<Heap>, Ptr<Heap>>(Ptr::to(&mut initiator.heap_mut()));
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/safepoint.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
