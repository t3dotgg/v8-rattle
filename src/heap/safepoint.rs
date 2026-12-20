// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/safepoint.cc, src/heap/safepoint.h

use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable, blocking_type, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_GlobalSafepointScope_0, __optional_move_base_IsolateSafepointScope_0,
};
use crate::lib::__vector::vector::vector_PerClientSafepointData;
use crate::lib::source_location::{__Cr_source_location___impl_value_04a7c, source_location};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_b0ac7};
use crate::src::common::globals::thread_kind;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_GlobalSafepointInterruptTask_0;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::gc_tracer::GCTracer_Scope;
use crate::src::heap::heap::{
    ClearStubCaches_Lambda, Heap, Heap_FreeLinearAllocationAreas_Lambda_3313,
    Heap_FreeLinearAllocationAreas_Lambda_3317, Heap_FreeSharedLinearAllocationAreasAndResetFreeLists_Lambda,
    Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1050, Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1057,
    Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1077,
    Heap_GarbageCollectionEpilogueInSafepoint_Lambda_call_Lambda, Heap_IterateRootsIncludingClients_Lambda,
    Heap_MakeLinearAllocationAreasIterable_Lambda_3298, Heap_MakeLinearAllocationAreasIterable_Lambda_3303,
    Heap_MarkSharedLinearAllocationAreasBlack_Lambda, Heap_PauseConcurrentThreadsInClients_Lambda,
    Heap_PerformGarbageCollection_Lambda, Heap_PerformHeapVerification_Lambda, IgnoreLocalGCRequests,
};
use crate::src::heap::incremental_marking::{
    IncrementalMarking_StartBlackAllocation_Lambda_383, IncrementalMarking_StartBlackAllocation_Lambda_391,
};
use crate::src::heap::local_heap::{
    LocalHeap, LocalHeap_AtomicThreadState, LocalHeap_ctor_Lambda, LocalHeap_dtor_Lambda, SetCurrentLocalHeapScope,
};
use crate::src::heap::mark_compact::{
    MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2886,
    MarkCompactCollector_MarkObjectsFromClientHeaps_Lambda, MarkCompactCollector_MarkRootsFromConservativeStack_Lambda,
    MarkCompactCollector_MarkRoots_Lambda, MarkCompactCollector_PinPreciseRootsIfNeeded_Lambda,
    MarkCompactCollector_UpdatePointersInClientHeaps_Lambda,
};
use crate::src::heap::marking_barrier::{
    MarkingBarrier_ActivateAll_Lambda_276, MarkingBarrier_ActivateAll_Lambda_283,
    MarkingBarrier_ActivateAll_Lambda_call_Lambda, MarkingBarrier_ActivateYoung_Lambda,
    MarkingBarrier_DeactivateAll_Lambda_325, MarkingBarrier_DeactivateAll_Lambda_331,
    MarkingBarrier_DeactivateAll_Lambda_call_Lambda, MarkingBarrier_DeactivateYoung_Lambda,
    MarkingBarrier_PublishAll_Lambda_367, MarkingBarrier_PublishAll_Lambda_373,
    MarkingBarrier_PublishAll_Lambda_call_Lambda, MarkingBarrier_PublishYoung_Lambda,
};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::V8;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::TimedHistogramScope;
use crate::src::objects::visitors::RootVisitor;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

impl IsolateSafepoint {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        IsolateSafepoint_Barrier::ctor(&raw mut (*this).barrier_);
        (*this).heap_ = heap;
        RecursiveMutex::ctor(&raw mut (*this).local_heaps_mutex_);
        (*this).local_heaps_head_ = std::ptr::null_mut::<LocalHeap>();
        (*this).active_safepoint_scopes_ = 0;
    }

    /// Methods for entering/leaving local safepoint scopes.
    pub unsafe fn EnterLocalSafepointScope(this: *mut Self) {
        // Safepoints need to be initiated on some main thread.
        Self::LockMutex(this, Isolate::main_thread_local_heap(Self::isolate(this)));
        (*this).active_safepoint_scopes_ = (*this).active_safepoint_scopes_.wrapping_add(1);
        if (*this).active_safepoint_scopes_ > 1 {
            return;
        }
        // Local safepoint can only be initiated on the isolate's main thread.
        let _timer = rt::scoped(TimedHistogramScope::new(
            Counters::gc_time_to_safepoint(Isolate::counters(Self::isolate(this))),
            std::ptr::null_mut::<Isolate>(),
            std::ptr::null_mut::<isize>(),
        ));
        let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::TIME_TO_SAFEPOINT,
            thread_kind::kMain,
        ));
        IsolateSafepoint_Barrier::Arm(&raw mut (*this).barrier_);
        rt::local!(running_local_heaps, base_SmallVector_fb147<*mut LocalHeap, 4>);
        <base_SmallVector_fb147<*mut LocalHeap, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(running_local_heaps);
        let _running_local_heaps = rt::guard(running_local_heaps);
        Self::SetSafepointRequestedFlags(this, isolate_safepoint_include_main_thread::kNo, running_local_heaps);
        IsolateSafepoint_Barrier::WaitUntilRunningThreadsInSafepoint(&raw mut (*this).barrier_, running_local_heaps);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerClientSafepointData {
    pub isolate_: *mut Isolate,
    pub running_: base_SmallVector_fb147<*mut LocalHeap, 4>,
}

impl PerClientSafepointData {
    #[inline]
    pub unsafe fn ctor_PerClientSafepointData_ref(this: *mut Self, p1: *mut Self) {
        (*this).isolate_ = (*p1).isolate_;
        <base_SmallVector_fb147<*mut LocalHeap, 4>>::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }, 32>(
            &raw mut (*this).running_,
            &raw mut (*p1).running_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<*mut LocalHeap, 4>>::base_dtor_3888b(&raw mut (*this).running_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        <base_SmallVector_fb147<*mut LocalHeap, 4>>::ctor::<{ base_kInlineSize_b0ac7 }>(&raw mut (*this).running_);
    }

    #[inline]
    pub unsafe fn safepoint(this: *const Self) -> *mut IsolateSafepoint { Heap::safepoint(Self::heap(this)) }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { Isolate::heap((*this).isolate_) }

    #[inline]
    pub unsafe fn running(this: *mut Self) -> *mut base_SmallVector_fb147<*mut LocalHeap, 4> {
        &raw mut (*this).running_
    }

    #[inline]
    pub unsafe fn running_const(this: *const Self) -> *const base_SmallVector_fb147<*mut LocalHeap, 4> {
        &raw const (*this).running_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointInterruptTask {
    pub base: CancelableTask,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointInterruptTask_vtable {
    pub destroy: unsafe fn(*mut GlobalSafepointInterruptTask),
    pub delete: unsafe fn(*mut GlobalSafepointInterruptTask),
    pub Run: unsafe fn(*mut GlobalSafepointInterruptTask),
    pub RunInternal: unsafe fn(*mut GlobalSafepointInterruptTask),
}

pub static GlobalSafepointInterruptTask_VTABLE: rt::Const<(
    rt::VTable<GlobalSafepointInterruptTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GlobalSafepointInterruptTask_vtable {
            destroy: GlobalSafepointInterruptTask::dtor,
            delete: |p0| unsafe {
                GlobalSafepointInterruptTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: GlobalSafepointInterruptTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GlobalSafepointInterruptTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                GlobalSafepointInterruptTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_Task))
                        as *mut GlobalSafepointInterruptTask,
                )
            },
            delete: |p0| unsafe {
                GlobalSafepointInterruptTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_Task))
                        as *mut GlobalSafepointInterruptTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GlobalSafepointInterruptTask, base.base_Task)) as *mut rt::c_void
                );
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl GlobalSafepointInterruptTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        CancelableTask::ctor(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_Cancelable.vptr =
            &raw const GlobalSafepointInterruptTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const GlobalSafepointInterruptTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap_ = heap;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        let local_heap = Heap::main_thread_local_heap((*this).heap_);
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new_LocalHeap_ptr(local_heap));
        LocalHeap::Safepoint(local_heap);
    }
}

impl IsolateSafepoint {
    /// Methods for entering/leaving global safepoint scopes.
    pub unsafe fn InitiateGlobalSafepointScope(
        this: *mut Self,
        initiator: *mut Isolate,
        client_data: *mut PerClientSafepointData,
    ) {
        GlobalSafepoint::AssertActive(Isolate::global_safepoint(Self::isolate(this)));
        Self::LockMutex(this, Isolate::main_thread_local_heap(initiator));
        (*this).active_safepoint_scopes_ = (*this).active_safepoint_scopes_.wrapping_add(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).active_safepoint_scopes_, 1);
        rt::check!(_cmp, V8_Fatal, c"++active_safepoint_scopes_ == 1");
        IsolateSafepoint_Barrier::Arm(&raw mut (*this).barrier_);
        Self::SetSafepointRequestedFlags(
            this,
            Self::ShouldIncludeMainThread(this, initiator),
            PerClientSafepointData::running(client_data),
        );
        if Self::isolate(this) != initiator {
            // An isolate might be waiting in the event loop. Post a task in order to
            // wake it up.
            TaskRunner::PostTask(
                rt::scoped(Heap::GetForegroundTaskRunner(
                    Isolate::heap(Self::isolate(this)),
                    task_priority::kUserBlocking,
                ))
                .0
                .op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_f114(
                    &mut rt::scoped(make_unique_GlobalSafepointInterruptTask_0((*this).heap_)).0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04a7c.p() }),
            );
            // Request an interrupt in case of long-running code.
            StackGuard::RequestGlobalSafepoint(Isolate::stack_guard(Self::isolate(this)));
        }
    }

    pub unsafe fn ShouldIncludeMainThread(
        this: *mut Self,
        initiator: *mut Isolate,
    ) -> IsolateSafepoint_IncludeMainThread {
        let is_initiator = Self::isolate(this) == initiator;
        if is_initiator {
            isolate_safepoint_include_main_thread::kNo
        } else {
            isolate_safepoint_include_main_thread::kYes
        }
    }

    pub unsafe fn SetSafepointRequestedFlags(
        this: *mut Self,
        include_main_thread: IsolateSafepoint_IncludeMainThread,
        running_local_heaps: *mut base_SmallVector_fb147<*mut LocalHeap, 4>,
    ) {
        // There needs to be at least one LocalHeap for the main thread.
        let mut local_heap = (*this).local_heaps_head_;
        while !local_heap.is_null() {
            'next: {
                if LocalHeap::is_main_thread(local_heap)
                    && include_main_thread == isolate_safepoint_include_main_thread::kNo
                {
                    break 'next;
                }
                let old_state = LocalHeap_AtomicThreadState::SetSafepointRequested(&raw mut (*local_heap).state_);
                if old_state.IsRunning() {
                    if (*v8_flags.p()).safepoint_bump_qos_class.to_bool() {
                        LocalHeap::BoostPriority(local_heap);
                    }
                    <base_SmallVector_fb147<*mut LocalHeap, 4>>::base_emplace_back_T_219_b70d1(
                        running_local_heaps,
                        &raw mut local_heap,
                    );
                }
                rt::check!(
                    !old_state.IsCollectionRequested() || LocalHeap::is_main_thread(local_heap),
                    V8_Fatal,
                    c"old_state.IsCollectionRequested() implies local_heap->is_main_thread()"
                );
                rt::check!(!old_state.IsSafepointRequested(), V8_Fatal, c"!old_state.IsSafepointRequested()");
            }
            local_heap = (*local_heap).next_;
        }
    }

    pub unsafe fn LockMutex(this: *mut Self, local_heap: *mut LocalHeap) {
        if !RecursiveMutex::TryLock(&raw mut (*this).local_heaps_mutex_) {
            // Safepoints are only used for GCs, so GC requests should be ignored by
            // default when parking for a safepoint.
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(LocalHeap::heap(local_heap)));
            LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_7e685(
                local_heap,
                IsolateSafepoint_LockMutex_Lambda { this_: this },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepoint_LockMutex_Lambda {
    pub this_: *mut IsolateSafepoint,
}

impl IsolateSafepoint_LockMutex_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { RecursiveMutex::Lock(&raw mut (*(*this).this_).local_heaps_mutex_); }
}

impl IsolateSafepoint {
    pub unsafe fn LeaveGlobalSafepointScope(this: *mut Self, initiator: *mut Isolate) {
        (*this).active_safepoint_scopes_ = (*this).active_safepoint_scopes_.wrapping_sub(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).active_safepoint_scopes_, 0);
        rt::check!(_cmp, V8_Fatal, c"--active_safepoint_scopes_ == 0");
        Self::ClearSafepointRequestedFlags(this, Self::ShouldIncludeMainThread(this, initiator));
        IsolateSafepoint_Barrier::Disarm(&raw mut (*this).barrier_);
        RecursiveMutex::Unlock(&raw mut (*this).local_heaps_mutex_);
    }

    pub unsafe fn LeaveLocalSafepointScope(this: *mut Self) {
        (*this).active_safepoint_scopes_ = (*this).active_safepoint_scopes_.wrapping_sub(1);
        if (*this).active_safepoint_scopes_ == 0 {
            Self::ClearSafepointRequestedFlags(this, isolate_safepoint_include_main_thread::kNo);
            IsolateSafepoint_Barrier::Disarm(&raw mut (*this).barrier_);
        }
        RecursiveMutex::Unlock(&raw mut (*this).local_heaps_mutex_);
    }

    pub unsafe fn ClearSafepointRequestedFlags(
        this: *mut Self,
        include_main_thread: IsolateSafepoint_IncludeMainThread,
    ) {
        let mut local_heap = (*this).local_heaps_head_;
        while !local_heap.is_null() {
            'next: {
                if LocalHeap::is_main_thread(local_heap)
                    && include_main_thread == isolate_safepoint_include_main_thread::kNo
                {
                    break 'next;
                }
                let old_state = LocalHeap_AtomicThreadState::ClearSafepointRequested(&raw mut (*local_heap).state_);
                rt::check!(old_state.IsParked(), V8_Fatal, c"old_state.IsParked()");
                rt::check!(old_state.IsSafepointRequested(), V8_Fatal, c"old_state.IsSafepointRequested()");
                rt::check!(
                    !old_state.IsCollectionRequested() || LocalHeap::is_main_thread(local_heap),
                    V8_Fatal,
                    c"old_state.IsCollectionRequested() implies local_heap->is_main_thread()"
                );
            }
            local_heap = (*local_heap).next_;
        }
    }

    /// Enter the safepoint from a running thread.
    pub unsafe fn WaitInSafepoint(this: *mut Self) {
        IsolateSafepoint_Barrier::WaitInSafepoint(&raw mut (*this).barrier_);
    }

    /// Wait until unpark operation is safe again.
    pub unsafe fn WaitInUnpark(this: *mut Self) { IsolateSafepoint_Barrier::WaitInUnpark(&raw mut (*this).barrier_); }

    /// Running thread reached a safepoint by parking itself.
    pub unsafe fn NotifyPark(this: *mut Self) { IsolateSafepoint_Barrier::NotifyPark(&raw mut (*this).barrier_); }

    /// Blocks until all running threads reached a safepoint.
    pub unsafe fn WaitUntilRunningThreadsInSafepoint(this: *mut Self, client_data: *const PerClientSafepointData) {
        IsolateSafepoint_Barrier::WaitUntilRunningThreadsInSafepoint(
            &raw mut (*this).barrier_,
            PerClientSafepointData::running_const(client_data),
        );
    }
}

impl IsolateSafepoint_Barrier {
    pub unsafe fn Arm(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).armed_ = true;
        (*this).stopped_ = 0;
    }

    pub unsafe fn Disarm(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        (*this).armed_ = false;
        (*this).stopped_ = 0;
        ConditionVariable::NotifyAll(&raw mut (*this).cv_resume_);
    }

    pub unsafe fn WaitUntilRunningThreadsInSafepoint(
        this: *mut Self,
        running_local_heaps: *const base_SmallVector_fb147<*mut LocalHeap, 4>,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let running_count = <base_SmallVector_fb147<*mut LocalHeap, 4>>::size(running_local_heaps);
        while (*this).stopped_ < running_count {
            ConditionVariable::Wait(&raw mut (*this).cv_stopped_, &raw mut (*this).mutex_);
        }
        if (*v8_flags.p()).safepoint_bump_qos_class.to_bool() {
            for running_local_heap in rt::values(
                <base_SmallVector_fb147<*mut LocalHeap, 4>>::begin_const(running_local_heaps),
                <base_SmallVector_fb147<*mut LocalHeap, 4>>::end_const(running_local_heaps),
            ) {
                LocalHeap::ResetPriority(running_local_heap);
            }
        }
    }

    pub unsafe fn NotifyPark(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        rt::check!(Self::IsArmed(this), V8_Fatal, c"IsArmed()");
        (*this).stopped_ = (*this).stopped_.wrapping_add(1);
        ConditionVariable::NotifyOne(&raw mut (*this).cv_stopped_);
    }

    pub unsafe fn WaitInSafepoint(this: *mut Self) {
        let this_1 = V8::GetCurrentPlatform();
        let _scoped_blocking_call = rt::scoped(Platform::CreateBlockingScope(this_1, blocking_type::kWillBlock));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        rt::check!(Self::IsArmed(this), V8_Fatal, c"IsArmed()");
        (*this).stopped_ = (*this).stopped_.wrapping_add(1);
        ConditionVariable::NotifyOne(&raw mut (*this).cv_stopped_);
        while Self::IsArmed(this) {
            ConditionVariable::Wait(&raw mut (*this).cv_resume_, &raw mut (*this).mutex_);
        }
    }

    pub unsafe fn WaitInUnpark(this: *mut Self) {
        let this_1 = V8::GetCurrentPlatform();
        let _scoped_blocking_call = rt::scoped(Platform::CreateBlockingScope(this_1, blocking_type::kWillBlock));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        while Self::IsArmed(this) {
            ConditionVariable::Wait(&raw mut (*this).cv_resume_, &raw mut (*this).mutex_);
        }
    }
}

impl IsolateSafepoint {
    /// Iterate handles in local heaps
    pub unsafe fn Iterate(this: *mut Self, visitor: *mut RootVisitor) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            LocalHeap::Iterate(current, visitor);
            current = (*current).next_;
        }
    }

    pub unsafe fn AssertMainThreadIsOnlyThread(this: *mut Self) {}

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { Heap::isolate((*this).heap_) }

    /// This method ensures a safepoint for this Isolate but only if it can avoid a
    /// GC. This will always succeed without a shared heap but it might fail when a
    /// shared GC already locked this local_heaps_mutex_.
    pub unsafe fn ReachSafepointWithoutTriggeringGC(
        ret: *mut __Cr_optional_695cf<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>,
        this: *mut Self,
    ) {
        if Isolate::has_shared_space(Self::isolate(this)) {
            if RecursiveMutex::TryLock(&raw mut (*this).local_heaps_mutex_) {
                // We only need this because EnterLocalSafepointScope() requires this. We
                // already hold the lock so no GC will happen.
                rt::local!(safepoint_scope, IsolateSafepointScope);
                IsolateSafepointScope::ctor(safepoint_scope, (*this).heap_);
                let _safepoint_scope = rt::guard(safepoint_scope);
                RecursiveMutex::Unlock(&raw mut (*this).local_heaps_mutex_);
                __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::ctor_IsolateSafepointScope_0(ret, safepoint_scope);
            } else {
                *ret = __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_new_nullopt_t_77985(nullopt);
            }
        } else {
            // We only need this because EnterLocalSafepointScope() requires this.
            // Without a shared heap EnterLocalSafepointScope() will not trigger a GC.
            rt::local!(safepoint_scope, IsolateSafepointScope);
            IsolateSafepointScope::ctor(safepoint_scope, (*this).heap_);
            let _safepoint_scope_2 = rt::guard(safepoint_scope);
            __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::ctor_IsolateSafepointScope_0(ret, safepoint_scope);
        }
    }
}

impl IsolateSafepointScope {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).safepoint_ = Heap::safepoint(heap);
        IsolateSafepoint::EnterLocalSafepointScope((*this).safepoint_);
    }

    pub unsafe fn ctor_IsolateSafepointScope_ref(this: *mut Self, other: *mut Self) {
        (*this).safepoint_ = (*other).safepoint_;
        (*other).safepoint_ = std::ptr::null_mut::<IsolateSafepoint>();
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).safepoint_.is_null() {
            IsolateSafepoint::LeaveLocalSafepointScope((*this).safepoint_);
        }
    }
}

impl GlobalSafepoint {
    pub unsafe fn ctor(this: *mut Self, group: *mut IsolateGroup) {
        (*this).group_ = group;
        RecursiveMutex::ctor(&raw mut (*this).clients_mutex_);
        (*this).clients_head_ = std::ptr::null_mut::<Isolate>();
        (*this).active_safepoint_scopes_ = 0;
    }

    pub unsafe fn shared_space_isolate(this: *const Self) -> *mut Isolate {
        IsolateGroup::shared_space_isolate((*this).group_)
    }

    pub unsafe fn AppendClient(this: *mut Self, client: *mut Isolate) {
        if !(*this).clients_head_.is_null() {
            (*(*this).clients_head_).global_safepoint_prev_client_isolate_ = client;
        }
        (*client).global_safepoint_prev_client_isolate_ = std::ptr::null_mut::<Isolate>();
        (*client).global_safepoint_next_client_isolate_ = (*this).clients_head_;
        (*this).clients_head_ = client;
    }

    pub unsafe fn RemoveClient(this: *mut Self, client: *mut Isolate) {
        if !(*client).global_safepoint_next_client_isolate_.is_null() {
            (*(*client).global_safepoint_next_client_isolate_).global_safepoint_prev_client_isolate_ =
                (*client).global_safepoint_prev_client_isolate_;
        }
        if !(*client).global_safepoint_prev_client_isolate_.is_null() {
            (*(*client).global_safepoint_prev_client_isolate_).global_safepoint_next_client_isolate_ =
                (*client).global_safepoint_next_client_isolate_;
        } else {
            (*this).clients_head_ = (*client).global_safepoint_next_client_isolate_;
        }
    }

    pub unsafe fn AssertNoClientsOnTearDown(this: *mut Self) {}

    pub unsafe fn EnterGlobalSafepointScope(this: *mut Self, initiator: *mut Isolate) {
        // Safepoints need to be initiated on some main thread.
        if !RecursiveMutex::TryLock(&raw mut (*this).clients_mutex_) {
            let _ignore_gc_requests = rt::scoped(IgnoreLocalGCRequests::new(Isolate::heap(initiator)));
            LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_cb762(
                Isolate::main_thread_local_heap(initiator),
                GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392 { this_: this },
            );
        }
        (*this).active_safepoint_scopes_ = (*this).active_safepoint_scopes_.wrapping_add(1);
        if (*this).active_safepoint_scopes_ > 1 {
            return;
        }
        let _timer = rt::scoped(TimedHistogramScope::new(
            Counters::gc_time_to_global_safepoint(Isolate::counters(initiator)),
            std::ptr::null_mut::<Isolate>(),
            std::ptr::null_mut::<isize>(),
        ));
        let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer(Isolate::heap(initiator)),
            GCTracer_Scope::TIME_TO_GLOBAL_SAFEPOINT,
            thread_kind::kMain,
        ));
        let mut clients = vector_PerClientSafepointData::new();
        let _clients = rt::guard(&raw mut clients);
        // Iterate all clients again to initiate the safepoint for all of them - even
        // if that means blocking.
        Self::internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_6e21d(
            this,
            GlobalSafepoint_EnterGlobalSafepointScope_Lambda_406 { clients: &raw mut clients, initiator },
        );
        // Now that safepoints were initiated for all clients, wait until all threads
        // of all clients reached a safepoint.
        for client in rt::each(
            vector_PerClientSafepointData::begin(&raw mut clients).__i_,
            vector_PerClientSafepointData::end(&raw mut clients).__i_,
        ) {
            IsolateSafepoint::WaitUntilRunningThreadsInSafepoint(PerClientSafepointData::safepoint(client), client);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392 {
    pub this_: *mut GlobalSafepoint,
}

impl GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392 {
    #[inline]
    pub unsafe fn call(this: *const Self) { RecursiveMutex::Lock(&raw mut (*(*this).this_).clients_mutex_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepoint_EnterGlobalSafepointScope_Lambda_406 {
    pub clients: *mut vector_PerClientSafepointData,
    pub initiator: *mut Isolate,
}

impl GlobalSafepoint_EnterGlobalSafepointScope_Lambda_406 {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        vector_PerClientSafepointData::emplace_back_Isolate_ptr_ref_Isolate_ptr_ref_1091((*this).clients, client);
        IsolateSafepoint::InitiateGlobalSafepointScope(
            Heap::safepoint(Isolate::heap(client)),
            (*this).initiator,
            vector_PerClientSafepointData::back((*this).clients),
        );
    }
}

impl GlobalSafepoint {
    pub unsafe fn LeaveGlobalSafepointScope(this: *mut Self, initiator: *mut Isolate) {
        (*this).active_safepoint_scopes_ = (*this).active_safepoint_scopes_.wrapping_sub(1);
        if (*this).active_safepoint_scopes_ == 0 {
            Self::internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_e884c(
                this,
                GlobalSafepoint_LeaveGlobalSafepointScope_Lambda { initiator },
            );
        }
        RecursiveMutex::Unlock(&raw mut (*this).clients_mutex_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepoint_LeaveGlobalSafepointScope_Lambda {
    pub initiator: *mut Isolate,
}

impl GlobalSafepoint_LeaveGlobalSafepointScope_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, client: *mut Isolate) {
        let client_heap = Isolate::heap(client);
        IsolateSafepoint::LeaveGlobalSafepointScope(Heap::safepoint(client_heap), (*this).initiator);
    }
}

impl GlobalSafepoint {
    pub unsafe fn IsRequestedForTesting(this: *mut Self) -> bool {
        if !RecursiveMutex::TryLock(&raw mut (*this).clients_mutex_) {
            return true;
        }
        RecursiveMutex::Unlock(&raw mut (*this).clients_mutex_);
        false
    }
}

impl GlobalSafepointScope {
    pub unsafe fn ctor(this: *mut Self, initiator: *mut Isolate) {
        (*this).initiator_ = initiator;
        GlobalSafepoint::EnterGlobalSafepointScope(Isolate::global_safepoint((*this).initiator_), (*this).initiator_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        GlobalSafepoint::LeaveGlobalSafepointScope(Isolate::global_safepoint((*this).initiator_), (*this).initiator_);
    }
}

impl SafepointScope {
    pub unsafe fn ctor(this: *mut Self, mut initiator: *mut Isolate, kind: SafepointKind) {
        (*this).isolate_safepoint_ =
            __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_new_5e35f(
            );
        (*this).global_safepoint_ =
            __Cr_optional_695cf::<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>::__Cr_new_5e35f();
        if kind == safepoint_kind::kIsolate {
            __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_emplace_Heap_ptr_0_Heap_ptr_ref_467_74f5e(&raw mut (*this).isolate_safepoint_, &mut Isolate::heap(initiator));
        } else {
            __Cr_optional_695cf::<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>::__Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_632ae(&raw mut (*this).global_safepoint_, &raw mut initiator);
        }
    }

    pub unsafe fn ctor_GlobalSafepointForSharedSpaceIsolateTag(
        this: *mut Self,
        mut initiator: *mut Isolate,
        p2: GlobalSafepointForSharedSpaceIsolateTag,
    ) {
        (*this).isolate_safepoint_ =
            __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_new_5e35f(
            );
        (*this).global_safepoint_ =
            __Cr_optional_695cf::<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>::__Cr_new_5e35f();
        if Isolate::is_shared_space_isolate(initiator) {
            __Cr_optional_695cf::<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>::__Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_632ae(&raw mut (*this).global_safepoint_, &raw mut initiator);
        } else {
            __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_emplace_Heap_ptr_0_Heap_ptr_ref_467_74f5e(&raw mut (*this).isolate_safepoint_, &mut Isolate::heap(initiator));
        }
    }
}

/// Used to bring all threads with heap access in an isolate to a safepoint such
/// that e.g. a garbage collection can be performed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepoint {
    pub barrier_: IsolateSafepoint_Barrier,
    pub heap_: *mut Heap,
    /// Mutex is used both for safepointing and adding/removing threads. A
    /// RecursiveMutex is needed since we need to support nested SafepointScopes.
    pub local_heaps_mutex_: RecursiveMutex,
    pub local_heaps_head_: *mut LocalHeap,
    pub active_safepoint_scopes_: i32,
}

impl IsolateSafepoint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RecursiveMutex::dtor(&raw mut (*this).local_heaps_mutex_);
        IsolateSafepoint_Barrier::dtor(&raw mut (*this).barrier_);
    }

    /// Iterate local heaps
    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_39217(
        this: *mut Self,
        callback: Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1050,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1050::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_3d06b(
        this: *mut Self,
        callback: Heap_GarbageCollectionEpilogueInSafepoint_Lambda_call_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            Heap_GarbageCollectionEpilogueInSafepoint_Lambda_call_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_9a70c(
        this: *mut Self,
        callback: Heap_MakeLinearAllocationAreasIterable_Lambda_3298,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            Heap_MakeLinearAllocationAreasIterable_Lambda_3298::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_c6263(
        this: *mut Self,
        callback: Heap_FreeLinearAllocationAreas_Lambda_3313,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            Heap_FreeLinearAllocationAreas_Lambda_3313::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_24471(
        this: *mut Self,
        callback: Heap_MarkSharedLinearAllocationAreasBlack_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            Heap_MarkSharedLinearAllocationAreasBlack_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_7c90b(
        this: *mut Self,
        callback: Heap_FreeSharedLinearAllocationAreasAndResetFreeLists_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            Heap_FreeSharedLinearAllocationAreasAndResetFreeLists_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_f5efb(
        this: *mut Self,
        callback: IncrementalMarking_StartBlackAllocation_Lambda_391,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            IncrementalMarking_StartBlackAllocation_Lambda_391::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_97492(
        this: *mut Self,
        callback: MarkingBarrier_ActivateAll_Lambda_276,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_ActivateAll_Lambda_276::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_1bbec(
        this: *mut Self,
        callback: MarkingBarrier_ActivateAll_Lambda_call_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_ActivateAll_Lambda_call_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_35149(
        this: *mut Self,
        callback: MarkingBarrier_ActivateYoung_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_ActivateYoung_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_1803a(
        this: *mut Self,
        callback: MarkingBarrier_DeactivateAll_Lambda_325,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_DeactivateAll_Lambda_325::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_f7cf8(
        this: *mut Self,
        callback: MarkingBarrier_DeactivateAll_Lambda_call_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_DeactivateAll_Lambda_call_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_e0301(
        this: *mut Self,
        callback: MarkingBarrier_DeactivateYoung_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_DeactivateYoung_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_47643(
        this: *mut Self,
        callback: MarkingBarrier_PublishAll_Lambda_367,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_PublishAll_Lambda_367::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_d15b1(
        this: *mut Self,
        callback: MarkingBarrier_PublishAll_Lambda_call_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_PublishAll_Lambda_call_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateLocalHeaps_Lambda_Lambda_40_b9fd5(
        this: *mut Self,
        callback: MarkingBarrier_PublishYoung_Lambda,
    ) {
        let mut current = (*this).local_heaps_head_;
        while !current.is_null() {
            MarkingBarrier_PublishYoung_Lambda::call(&raw const callback, current);
            current = (*current).next_;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepoint_Barrier {
    pub mutex_: Mutex,
    pub cv_resume_: ConditionVariable,
    pub cv_stopped_: ConditionVariable,
    pub armed_: bool,
    pub stopped_: usize,
}

impl IsolateSafepoint_Barrier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConditionVariable::dtor(&raw mut (*this).cv_stopped_);
        ConditionVariable::dtor(&raw mut (*this).cv_resume_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn IsArmed(this: *mut Self) -> bool { (*this).armed_ }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).cv_resume_);
        ConditionVariable::ctor(&raw mut (*this).cv_stopped_);
        (*this).armed_ = false;
        (*this).stopped_ = 0;
    }
}

pub type IsolateSafepoint_IncludeMainThread = i32;
pub mod isolate_safepoint_include_main_thread {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

impl IsolateSafepoint {
    #[inline]
    pub unsafe fn AddLocalHeap_Lambda(this: *mut Self, local_heap: *mut LocalHeap, callback: LocalHeap_ctor_Lambda) {
        // Safepoint holds this lock in order to stop threads from starting or
        // stopping.
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).local_heaps_mutex_));
        // Additional code protected from safepoint
        LocalHeap_ctor_Lambda::call(&raw const callback);
        // Add list to doubly-linked list
        if !(*this).local_heaps_head_.is_null() {
            (*(*this).local_heaps_head_).prev_ = local_heap;
        }
        (*local_heap).prev_ = std::ptr::null_mut::<LocalHeap>();
        (*local_heap).next_ = (*this).local_heaps_head_;
        (*this).local_heaps_head_ = local_heap;
    }

    #[inline]
    pub unsafe fn RemoveLocalHeap_Lambda(this: *mut Self, local_heap: *mut LocalHeap, callback: LocalHeap_dtor_Lambda) {
        let _guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).local_heaps_mutex_));
        // Additional code protected from safepoint
        LocalHeap_dtor_Lambda::call(&raw const callback);
        // Remove list from doubly-linked list
        if !(*local_heap).next_.is_null() {
            (*(*local_heap).next_).prev_ = (*local_heap).prev_;
        }
        if !(*local_heap).prev_.is_null() {
            (*(*local_heap).prev_).next_ = (*local_heap).next_;
        } else {
            (*this).local_heaps_head_ = (*local_heap).next_;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateSafepointScope {
    pub safepoint_: *mut IsolateSafepoint,
}

impl rt::Destroy for IsolateSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateSafepointScope) { IsolateSafepointScope::dtor(this) }
}

/// Used for reaching a global safepoint, a safepoint across all client isolates
/// of the shared isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepoint {
    pub group_: *mut IsolateGroup,
    /// RecursiveMutex is needed since we need to support nested
    /// GlobalSafepointScopes.
    pub clients_mutex_: RecursiveMutex,
    pub clients_head_: *mut Isolate,
    pub active_safepoint_scopes_: i32,
}

impl GlobalSafepoint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RecursiveMutex::dtor(&raw mut (*this).clients_mutex_); }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_5d331(
        this: *mut Self,
        callback: Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1057,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1057::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_5fe4f(
        this: *mut Self,
        callback: Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1077,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                Heap_GarbageCollectionEpilogueInSafepoint_Lambda_1077::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_770a5(
        this: *mut Self,
        callback: ClearStubCaches_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                ClearStubCaches_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_9d83c(
        this: *mut Self,
        callback: Heap_PerformGarbageCollection_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                Heap_PerformGarbageCollection_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_98bd4(
        this: *mut Self,
        callback: Heap_PerformHeapVerification_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_18cad(
        this: *mut Self,
        callback: Heap_PauseConcurrentThreadsInClients_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                Heap_PauseConcurrentThreadsInClients_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_f4e10(
        this: *mut Self,
        callback: Heap_MakeLinearAllocationAreasIterable_Lambda_3303,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                Heap_MakeLinearAllocationAreasIterable_Lambda_3303::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_38b7e(
        this: *mut Self,
        callback: Heap_FreeLinearAllocationAreas_Lambda_3317,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                Heap_FreeLinearAllocationAreas_Lambda_3317::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_09544(
        this: *mut Self,
        callback: Heap_IterateRootsIncludingClients_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                Heap_IterateRootsIncludingClients_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_fe35e(
        this: *mut Self,
        callback: IncrementalMarking_StartBlackAllocation_Lambda_383,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                IncrementalMarking_StartBlackAllocation_Lambda_383::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_f5a95(
        this: *mut Self,
        callback: MarkCompactCollector_MarkRoots_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkCompactCollector_MarkRoots_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_dcb02(
        this: *mut Self,
        callback: MarkCompactCollector_MarkRootsFromConservativeStack_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkCompactCollector_MarkRootsFromConservativeStack_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_dfab8(
        this: *mut Self,
        callback: MarkCompactCollector_MarkObjectsFromClientHeaps_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkCompactCollector_MarkObjectsFromClientHeaps_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_48181(
        this: *mut Self,
        callback: MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2886,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2886::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_8298c(
        this: *mut Self,
        callback: MarkCompactCollector_PinPreciseRootsIfNeeded_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkCompactCollector_PinPreciseRootsIfNeeded_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_1f6a0(
        this: *mut Self,
        callback: MarkCompactCollector_UpdatePointersInClientHeaps_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkCompactCollector_UpdatePointersInClientHeaps_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_aa6f4(
        this: *mut Self,
        callback: MarkingBarrier_ActivateAll_Lambda_283,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkingBarrier_ActivateAll_Lambda_283::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_56935(
        this: *mut Self,
        callback: MarkingBarrier_DeactivateAll_Lambda_331,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkingBarrier_DeactivateAll_Lambda_331::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_2d9ef(
        this: *mut Self,
        callback: MarkingBarrier_PublishAll_Lambda_373,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                MarkingBarrier_PublishAll_Lambda_373::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_645da(
        this: *mut Self,
        callback: GlobalSafepoint_EnterGlobalSafepointScope_Lambda_406,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                GlobalSafepoint_EnterGlobalSafepointScope_Lambda_406::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateClientIsolates_Lambda_Lambda_195_ac939(
        this: *mut Self,
        callback: GlobalSafepoint_LeaveGlobalSafepointScope_Lambda,
    ) {
        let mut current = (*this).clients_head_;
        while !current.is_null() {
            {
                let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(current));
                GlobalSafepoint_LeaveGlobalSafepointScope_Lambda::call(&raw const callback, current);
            }
            current = (*current).global_safepoint_next_client_isolate_;
        }
    }

    #[inline]
    pub unsafe fn internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_25495(
        this: *mut Self,
        callback: IncrementalMarking_StartBlackAllocation_Lambda_383,
    ) {
        let shared_isolate = Self::shared_space_isolate(this);
        IncrementalMarking_StartBlackAllocation_Lambda_383::call(&raw const callback, shared_isolate);
        Self::internal_IterateClientIsolates_Lambda_Lambda_195_fe35e(this, callback);
    }

    #[inline]
    pub unsafe fn internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_6e21d(
        this: *mut Self,
        callback: GlobalSafepoint_EnterGlobalSafepointScope_Lambda_406,
    ) {
        let shared_isolate = Self::shared_space_isolate(this);
        GlobalSafepoint_EnterGlobalSafepointScope_Lambda_406::call(&raw const callback, shared_isolate);
        Self::internal_IterateClientIsolates_Lambda_Lambda_195_645da(this, callback);
    }

    #[inline]
    pub unsafe fn internal_IterateSharedSpaceAndClientIsolates_Lambda_Lambda_206_e884c(
        this: *mut Self,
        callback: GlobalSafepoint_LeaveGlobalSafepointScope_Lambda,
    ) {
        let shared_isolate = Self::shared_space_isolate(this);
        GlobalSafepoint_LeaveGlobalSafepointScope_Lambda::call(&raw const callback, shared_isolate);
        Self::internal_IterateClientIsolates_Lambda_Lambda_195_ac939(this, callback);
    }

    #[inline]
    pub unsafe fn AssertActive(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointScope {
    pub initiator_: *mut Isolate,
}

impl rt::Destroy for GlobalSafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalSafepointScope) { GlobalSafepointScope::dtor(this) }
}

pub type SafepointKind = i32;
pub mod safepoint_kind {
    pub const kIsolate: i32 = 0;
    pub const kGlobal: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSafepointForSharedSpaceIsolateTag {
    pub _empty: u8,
}

pub const kGlobalSafepointForSharedSpaceIsolate: GlobalSafepointForSharedSpaceIsolateTag =
    GlobalSafepointForSharedSpaceIsolateTag { _empty: 0 };

pub static kGlobalSafepointForSharedSpaceIsolate_: rt::Const<GlobalSafepointForSharedSpaceIsolateTag> =
    rt::Const::new(kGlobalSafepointForSharedSpaceIsolate);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointScope {
    pub isolate_safepoint_: __Cr_optional_695cf<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>,
    pub global_safepoint_: __Cr_optional_695cf<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>,
}

impl rt::Destroy for SafepointScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SafepointScope) { SafepointScope::dtor(this) }
}

impl SafepointScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<GlobalSafepointScope, __optional_move_base_GlobalSafepointScope_0>::__Cr_dtor_784e6(
            &raw mut (*this).global_safepoint_,
        );
        __Cr_optional_695cf::<IsolateSafepointScope, __optional_move_base_IsolateSafepointScope_0>::__Cr_dtor_f5cb7(
            &raw mut (*this).isolate_safepoint_,
        );
    }
}
