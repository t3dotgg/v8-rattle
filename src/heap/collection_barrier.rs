// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/collection-barrier.cc, src/heap/collection-barrier.h

use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable, blocking_type};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_u8};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::{__Cr_source_location___impl_value_24a88, source_location};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::globals::{RequestedGCKind, requested_gc_kind};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_b823;
use crate::src::execution::isolate::{ExecutionAccess, Isolate, SetCurrentIsolateScope};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCollectionInterruptTask {
    pub base: CancelableTask,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCollectionInterruptTask_vtable {
    pub destroy: unsafe fn(*mut BackgroundCollectionInterruptTask),
    pub delete: unsafe fn(*mut BackgroundCollectionInterruptTask),
    pub Run: unsafe fn(*mut BackgroundCollectionInterruptTask),
    pub RunInternal: unsafe fn(*mut BackgroundCollectionInterruptTask),
}

pub static BackgroundCollectionInterruptTask_VTABLE: rt::Const<(
    rt::VTable<BackgroundCollectionInterruptTask_vtable>,
    rt::VTable<Task_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCollectionInterruptTask_vtable {
            destroy: BackgroundCollectionInterruptTask::dtor,
            delete: |p0| unsafe {
                BackgroundCollectionInterruptTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: BackgroundCollectionInterruptTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BackgroundCollectionInterruptTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                BackgroundCollectionInterruptTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_Task))
                        as *mut BackgroundCollectionInterruptTask,
                )
            },
            delete: |p0| unsafe {
                BackgroundCollectionInterruptTask::dtor(
                    (p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_Task))
                        as *mut BackgroundCollectionInterruptTask,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_Task))
                    as *mut rt::c_void);
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl BackgroundCollectionInterruptTask {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        CancelableTask::ctor(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_Cancelable.vptr =
            &raw const BackgroundCollectionInterruptTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const BackgroundCollectionInterruptTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).heap_ = heap;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap_)));
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(Heap::isolate((*this).heap_)));
        Heap::PerformRequestedGC((*this).heap_, Isolate::main_thread_local_heap(Heap::isolate((*this).heap_)));
    }
}

impl CollectionBarrier_CollectionRequest {
    /// Sets `kind` flag and returns true if a flag of equal or higher priority
    /// was previously set.
    pub unsafe fn Set(this: *mut Self, kind: RequestedGCKind) -> bool {
        let previous_state =
            __Cr___atomic_base_b8bb1::<u8>::fetch_or(&raw mut (*this).state_.base, kind, memory_order_relaxed);
        previous_state >= kind
    }

    /// Clears `kind` and any lower priority flag and returns true if `kind` was
    /// previously set.
    pub unsafe fn Clear(this: *mut Self, kind: RequestedGCKind) -> bool {
        let previous_state = __Cr___atomic_base_b8bb1::<u8>::fetch_and(
            &raw mut (*this).state_.base,
            !(kind | kind.wrapping_sub(1)),
            memory_order_relaxed,
        );
        (previous_state & kind) != 0
    }

    /// Clear all flags.
    pub unsafe fn ClearAll(this: *mut Self) {
        <__Cr___atomic_base_65f19<u8>>::store(&raw mut (*this).state_.base.base, 0, memory_order_relaxed);
    }

    /// Returns whether `kind` flag was set.
    pub unsafe fn Has(this: *const Self, kind: RequestedGCKind) -> bool {
        (<__Cr___atomic_base_65f19<u8>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).state_.base.base,
            memory_order_relaxed,
        ) & kind)
            != 0
    }

    /// Returns true if any flag is set.
    pub unsafe fn HasAny(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<u8>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).state_.base.base,
            memory_order_relaxed,
        ) != 0
    }

    /// Returns the highest priority flag if any, or std::nullopt.
    pub unsafe fn Get(this: *const Self) -> __Cr_optional_15d95<u8> {
        let state = <__Cr___atomic_base_65f19<u8>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).state_.base.base,
            memory_order_relaxed,
        );
        if (state & requested_gc_kind::kLastResort) != 0 {
            return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(requested_gc_kind::kLastResort);
        } else if (state & requested_gc_kind::kMajor) != 0 {
            return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(requested_gc_kind::kMajor);
        }
        __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
    }
}

impl CollectionBarrier {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, mut foreground_task_runner: shared_ptr<TaskRunner>) {
        let _foreground_task_runner = rt::guard(&raw mut foreground_task_runner);
        (*this).heap_ = heap;
        Mutex::ctor(&raw mut (*this).mutex_);
        ConditionVariable::ctor(&raw mut (*this).cv_wakeup_);
        (*this).major_timer_ = ElapsedTimer::new();
        (*this).last_resort_timer_ = ElapsedTimer::new();
        (*this).collection_request_ = CollectionBarrier_CollectionRequest::new();
        (*this).collection_performed_ = false;
        (*this).shutdown_requested_ = false;
        (*this).foreground_task_runner_ = <shared_ptr<TaskRunner>>::__Cr_new_T_d58d3(foreground_task_runner);
    }

    /// Returns the requested collection kind if any.
    pub unsafe fn RequestedGC(this: *mut Self) -> __Cr_optional_15d95<u8> {
        CollectionBarrier_CollectionRequest::Get(&raw const (*this).collection_request_)
    }

    /// Requests a GC from the main thread. Returns whether GC was successfully
    /// requested. Requesting a GC can fail when isolate shutdown was already
    /// initiated.
    pub unsafe fn TryRequestGC(this: *mut Self, kind: RequestedGCKind) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).shutdown_requested_ {
            return false;
        }
        let already_requested = CollectionBarrier_CollectionRequest::Set(&raw mut (*this).collection_request_, kind);
        // Each kind has its own timer, so start it even when a higher priority GC is
        // already pending (in which case `already_requested` is true). Without
        // starting it here, a thread requesting kMajor while kLastResort is already
        // pending would leave major_timer_ unstarted and trip the timer CHECKs in
        // AwaitCollectionBackground() / StopTimeToCollectionTimer().
        let timer = Self::GetTimerForCollectionRequest(this, kind);
        if !(*timer).IsStarted() {
            ElapsedTimer::Start(timer);
        }
        // The first thread that requests this kind of GC needs to activate the stack
        // guard and post the task.
        if !already_requested {
            let isolate = Heap::isolate((*this).heap_);
            let _access = rt::scoped(ExecutionAccess::new(isolate));
            StackGuard::RequestGC(Isolate::stack_guard(isolate));
            TaskRunner::PostTask(
                (*this).foreground_task_runner_.op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_7b6f(&mut rt::scoped(make_unique_b823((*this).heap_)).0),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24a88.p() }),
            );
        }
        true
    }

    /// Resumes all threads waiting for GC when tear down starts.
    pub unsafe fn NotifyShutdownRequested(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).major_timer_.IsStarted() {
            ElapsedTimer::Stop(&raw mut (*this).major_timer_);
        }
        if (*this).last_resort_timer_.IsStarted() {
            ElapsedTimer::Stop(&raw mut (*this).last_resort_timer_);
        }
        (*this).shutdown_requested_ = true;
        ConditionVariable::NotifyAll(&raw mut (*this).cv_wakeup_);
    }

    /// Resumes threads waiting for collection of `kind`.
    pub unsafe fn ResumeThreadsAwaitingCollection(this: *mut Self, kind: RequestedGCKind) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let was_requested = CollectionBarrier_CollectionRequest::Clear(&raw mut (*this).collection_request_, kind);
        if was_requested {
            (*this).collection_performed_ = true;
            ConditionVariable::NotifyAll(&raw mut (*this).cv_wakeup_);
        }
    }

    /// Cancels collection if one was requested and resumes threads waiting for GC.
    pub unsafe fn CancelCollectionAndResumeThreads(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if (*this).major_timer_.IsStarted() {
            ElapsedTimer::Stop(&raw mut (*this).major_timer_);
        }
        if (*this).last_resort_timer_.IsStarted() {
            ElapsedTimer::Stop(&raw mut (*this).last_resort_timer_);
        }
        CollectionBarrier_CollectionRequest::ClearAll(&raw mut (*this).collection_request_);
        (*this).collection_performed_ = false;
        ConditionVariable::NotifyAll(&raw mut (*this).cv_wakeup_);
    }

    /// This is the method use by background threads to request and wait for GC of
    /// `kind`. Returns whether a GC was performed.
    pub unsafe fn AwaitCollectionBackground(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        kind: RequestedGCKind,
    ) -> bool {
        {
            // Update flag before parking this thread, this guarantees that the flag is
            // set before the next GC.
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            if (*this).shutdown_requested_ {
                return false;
            }
            // Collection was cancelled by the main thread.
            if !CollectionBarrier_CollectionRequest::Has(&raw const (*this).collection_request_, kind) {
                return false;
            }
            rt::check!(
                (*Self::GetTimerForCollectionRequest(this, kind)).IsStarted(),
                V8_Fatal,
                c"GetTimerForCollectionRequest(kind).IsStarted()"
            );
        }
        let mut collection_performed = false;
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_6abec(
            local_heap,
            CollectionBarrier_AwaitCollectionBackground_Lambda {
                this_: this,
                collection_performed: &raw mut collection_performed,
                kind,
            },
        );
        collection_performed
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrier_AwaitCollectionBackground_Lambda {
    pub this_: *mut CollectionBarrier,
    pub collection_performed: *mut bool,
    pub kind: RequestedGCKind,
}

impl CollectionBarrier_AwaitCollectionBackground_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Notify Chromium that this thread is about to block. This allows the
        // ThreadPool to spawn a new thread to prevent starvation.
        let this_1 = V8::GetCurrentPlatform();
        let _scoped_blocking_call = rt::scoped(Platform::CreateBlockingScope(this_1, blocking_type::kWillBlock));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).this_).mutex_));
        while CollectionBarrier_CollectionRequest::Has(&raw const (*(*this).this_).collection_request_, (*this).kind) {
            if (*(*this).this_).shutdown_requested_ {
                *(*this).collection_performed = false;
                return;
            }
            ConditionVariable::Wait(&raw mut (*(*this).this_).cv_wakeup_, &raw mut (*(*this).this_).mutex_);
        }
        // Collection may have been cancelled while blocking for it.
        *(*this).collection_performed = (*(*this).this_).collection_performed_;
    }
}

impl CollectionBarrier {
    /// Stops the TimeToCollection timer when starting the GC.
    pub unsafe fn StopTimeToCollectionTimer(this: *mut Self, kind: RequestedGCKind) {
        if CollectionBarrier_CollectionRequest::Has(&raw const (*this).collection_request_, kind) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
            let timer = Self::GetTimerForCollectionRequest(this, kind);
            // The first thread that requests the GC, starts the timer first and *then*
            // parks itself. Since we are in a safepoint here, the timer is always
            // initialized here already.
            rt::check!((*timer).IsStarted(), V8_Fatal, c"timer.IsStarted()");
            let delta = ElapsedTimer::Elapsed(timer);
            TimedHistogram::AddTimedSample(
                Counters::gc_time_to_collection_on_background(Isolate::counters(Heap::isolate((*this).heap_))),
                delta,
            );
            ElapsedTimer::Stop(timer);
        }
    }

    pub unsafe fn GetTimerForCollectionRequest(this: *mut Self, kind: RequestedGCKind) -> *mut ElapsedTimer {
        if kind == requested_gc_kind::kLastResort {
            &raw mut (*this).last_resort_timer_
        } else {
            &raw mut (*this).major_timer_
        }
    }
}

/// This class stops and resumes all background threads waiting for GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrier {
    pub heap_: *mut Heap,
    pub mutex_: Mutex,
    pub cv_wakeup_: ConditionVariable,
    pub major_timer_: ElapsedTimer,
    pub last_resort_timer_: ElapsedTimer,
    /// Flag that main thread checks whether a GC was requested from the background
    /// thread.
    pub collection_request_: CollectionBarrier_CollectionRequest,
    /// Set to true when a GC was performed, false in case it was canceled because
    /// the main thread parked itself without running the GC.
    pub collection_performed_: bool,
    /// Will be set as soon as Isolate starts tear down.
    pub shutdown_requested_: bool,
    /// Used to post tasks on the main thread.
    pub foreground_task_runner_: shared_ptr<TaskRunner>,
}

impl CollectionBarrier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).foreground_task_runner_);
        ConditionVariable::dtor(&raw mut (*this).cv_wakeup_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrier_CollectionRequest {
    pub state_: atomic_u8,
}

impl CollectionBarrier_CollectionRequest {
    #[inline]
    pub unsafe fn new() -> Self { Self { state_: atomic_u8::__Cr_new_T_c444d(0) } }
}
