// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/collection-barrier.cc, src/heap/collection-barrier.h

use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{BlockingType, Task, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{Delete, default_delete, make_unique_5, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_392_VALUE, source_location};
use crate::src::base::logging::check;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::globals::{RequestedGCKind, requested_gc_kind};
use crate::src::execution::isolate::{ExecutionAccess, Isolate, SetCurrentIsolateScope};
use crate::src::execution::local_isolate::Call;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, TimedHistogram};
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;

/// This class stops and resumes all background threads waiting for GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrier {
    pub heap: *mut Heap,
    pub mutex: Mutex,
    pub cv_wakeup: ConditionVariable,
    pub major_timer: ElapsedTimer,
    pub last_resort_timer: ElapsedTimer,
    /// Flag that main thread checks whether a GC was requested from the background
    /// thread.
    pub collection_request: CollectionRequest,
    /// Set to true when a GC was performed, false in case it was canceled because
    /// the main thread parked itself without running the GC.
    pub collection_performed: bool,
    /// Will be set as soon as Isolate starts tear down.
    pub shutdown_requested: bool,
    /// Used to post tasks on the main thread.
    pub foreground_task_runner: shared_ptr<TaskRunner>,
}

impl CollectionBarrier {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).foreground_task_runner);
        ConditionVariable::destroy(&raw mut (*this).cv_wakeup);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

rt::forward!(CollectionBarrier as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionRequest {
    pub state: atomic<u8, AtomicBaseTrue<u8>>,
}

impl CollectionRequest {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: atomic::<u8, AtomicBaseTrue<u8>>::from_d(0) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCollectionInterruptTask {
    pub base: CancelableTask,
    pub heap: *mut Heap,
}

impl BackgroundCollectionInterruptTask {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        CancelableTask::construct(this as *mut CancelableTask, Heap::isolate(heap));
        (*this).base.base_cancelable.vptr = rt::table!(BACKGROUND_COLLECTION_INTERRUPT_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(BACKGROUND_COLLECTION_INTERRUPT_TASK_VTABLE, 1);
        (*this).heap = heap;
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const BackgroundCollectionInterruptTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(this: *mut Self) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap)));
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(Heap::isolate((*this).heap)));
        Heap::perform_requested_gc((*this).heap, Isolate::main_thread_local_heap(Heap::isolate((*this).heap)));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCollectionInterruptTaskVtable {
    pub destroy: unsafe fn(*mut BackgroundCollectionInterruptTask),
    pub delete: unsafe fn(*mut BackgroundCollectionInterruptTask),
    pub run: unsafe fn(*mut BackgroundCollectionInterruptTask),
    pub run_internal: unsafe fn(*mut BackgroundCollectionInterruptTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static BACKGROUND_COLLECTION_INTERRUPT_TASK_VTABLE: rt::Const<(
    rt::VTable<BackgroundCollectionInterruptTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackgroundCollectionInterruptTaskVtable {
            destroy: BackgroundCollectionInterruptTask::destroy,
            delete: |p0| unsafe {
                BackgroundCollectionInterruptTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: BackgroundCollectionInterruptTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(BackgroundCollectionInterruptTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                BackgroundCollectionInterruptTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
                        as *mut BackgroundCollectionInterruptTask,
                )
            },
            delete: |p0| unsafe {
                BackgroundCollectionInterruptTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
                        as *mut BackgroundCollectionInterruptTask,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
                    as *mut rt::c_void);
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(BackgroundCollectionInterruptTask as Construct<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);
rt::forward!(BackgroundCollectionInterruptTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CollectionRequest {
    /// Sets `kind` flag and returns true if a flag of equal or higher priority
    /// was previously set.
    pub unsafe fn set(this: *mut Self, kind: RequestedGCKind) -> bool {
        let previous_state = AtomicBaseTrue::<u8>::fetch_or(&raw mut (*this).state.base, kind, MEMORY_ORDER_RELAXED);
        previous_state >= kind
    }

    /// Clears `kind` and any lower priority flag and returns true if `kind` was
    /// previously set.
    pub unsafe fn clear(this: *mut Self, kind: RequestedGCKind) -> bool {
        let previous_state = AtomicBaseTrue::<u8>::fetch_and(
            &raw mut (*this).state.base,
            !(kind | kind.wrapping_sub(1)),
            MEMORY_ORDER_RELAXED,
        );
        (previous_state & kind) != 0
    }

    /// Clear all flags.
    pub unsafe fn clear_all(this: *mut Self) {
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::store(
            &raw mut (*this).state.base.base,
            0,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Returns whether `kind` flag was set.
    pub unsafe fn has(this: *const Self, kind: RequestedGCKind) -> bool {
        (__atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(
            &raw const (*this).state.base.base,
            MEMORY_ORDER_RELAXED,
        ) & kind)
            != 0
    }

    /// Returns true if any flag is set.
    pub unsafe fn has_any(this: *const Self) -> bool {
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*this).state.base.base, MEMORY_ORDER_RELAXED)
            != 0
    }

    /// Returns the highest priority flag if any, or std::nullopt.
    pub unsafe fn get(this: *const Self) -> optional<u8> {
        let state = __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(
            &raw const (*this).state.base.base,
            MEMORY_ORDER_RELAXED,
        );
        if (state & requested_gc_kind::LAST_RESORT) != 0 {
            return optional::from_v(requested_gc_kind::LAST_RESORT);
        } else if (state & requested_gc_kind::MAJOR) != 0 {
            return optional::from_v(requested_gc_kind::MAJOR);
        }
        optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

impl CollectionBarrier {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, mut foreground_task_runner: shared_ptr<TaskRunner>) {
        let _foreground_task_runner = rt::guard(&raw mut foreground_task_runner);
        (*this).heap = heap;
        Mutex::construct(&raw mut (*this).mutex);
        ConditionVariable::construct(&raw mut (*this).cv_wakeup);
        (*this).major_timer = ElapsedTimer::new();
        (*this).last_resort_timer = ElapsedTimer::new();
        (*this).collection_request = CollectionRequest::new();
        (*this).collection_performed = false;
        (*this).shutdown_requested = false;
        (*this).foreground_task_runner = <shared_ptr<TaskRunner>>::new_copy(foreground_task_runner);
    }

    /// Returns the requested collection kind if any.
    pub unsafe fn requested_gc(this: *mut Self) -> optional<u8> {
        CollectionRequest::get(&raw const (*this).collection_request)
    }

    /// Requests a GC from the main thread. Returns whether GC was successfully
    /// requested. Requesting a GC can fail when isolate shutdown was already
    /// initiated.
    pub unsafe fn try_request_gc(this: *mut Self, kind: RequestedGCKind) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if (*this).shutdown_requested {
            return false;
        }
        let already_requested = CollectionRequest::set(&raw mut (*this).collection_request, kind);
        // Each kind has its own timer, so start it even when a higher priority GC is
        // already pending (in which case `already_requested` is true). Without
        // starting it here, a thread requesting kMajor while kLastResort is already
        // pending would leave major_timer unstarted and trip the timer CHECKs in
        // await_collection_background() / stop_time_to_collection_timer().
        let timer = Self::get_timer_for_collection_request(this, kind);
        if !(*timer).is_started() {
            ElapsedTimer::start(timer);
        }
        // The first thread that requests this kind of GC needs to activate the stack
        // guard and post the task.
        if !already_requested {
            let isolate = Heap::isolate((*this).heap);
            let _access = rt::scoped(ExecutionAccess::new(isolate));
            StackGuard::request_gc(Isolate::stack_guard(isolate));
            TaskRunner::post_task(
                (*this).foreground_task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_background_collection_interrupt_task(
                    &mut rt::scoped(make_unique_5::<Heap, BackgroundCollectionInterruptTask>((*this).heap)).0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_392_VALUE.p() }),
            );
        }
        true
    }

    /// Resumes all threads waiting for GC when tear down starts.
    pub unsafe fn notify_shutdown_requested(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if (*this).major_timer.is_started() {
            ElapsedTimer::stop(&raw mut (*this).major_timer);
        }
        if (*this).last_resort_timer.is_started() {
            ElapsedTimer::stop(&raw mut (*this).last_resort_timer);
        }
        (*this).shutdown_requested = true;
        ConditionVariable::notify_all(&raw mut (*this).cv_wakeup);
    }

    /// Resumes threads waiting for collection of `kind`.
    pub unsafe fn resume_threads_awaiting_collection(this: *mut Self, kind: RequestedGCKind) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let was_requested = CollectionRequest::clear(&raw mut (*this).collection_request, kind);
        if was_requested {
            (*this).collection_performed = true;
            ConditionVariable::notify_all(&raw mut (*this).cv_wakeup);
        }
    }

    /// Cancels collection if one was requested and resumes threads waiting for GC.
    pub unsafe fn cancel_collection_and_resume_threads(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if (*this).major_timer.is_started() {
            ElapsedTimer::stop(&raw mut (*this).major_timer);
        }
        if (*this).last_resort_timer.is_started() {
            ElapsedTimer::stop(&raw mut (*this).last_resort_timer);
        }
        CollectionRequest::clear_all(&raw mut (*this).collection_request);
        (*this).collection_performed = false;
        ConditionVariable::notify_all(&raw mut (*this).cv_wakeup);
    }

    /// This is the method use by background threads to request and wait for GC of
    /// `kind`. Returns whether a GC was performed.
    pub unsafe fn await_collection_background(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        kind: RequestedGCKind,
    ) -> bool {
        {
            // Update flag before parking this thread, this guarantees that the flag is
            // set before the next GC.
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            if (*this).shutdown_requested {
                return false;
            }
            // Collection was cancelled by the main thread.
            if !CollectionRequest::has(&raw const (*this).collection_request, kind) {
                return false;
            }
            check!(
                (*Self::get_timer_for_collection_request(this, kind)).is_started(),
                c"GetTimerForCollectionRequest(kind).IsStarted()"
            );
        }
        let mut collection_performed = false;
        LocalHeap::execute_while_parked::<AwaitCollectionBackgroundClosure>(
            local_heap,
            AwaitCollectionBackgroundClosure { this_: this, collection_performed: &raw mut collection_performed, kind },
        );
        collection_performed
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitCollectionBackgroundClosure {
    pub this_: *mut CollectionBarrier,
    pub collection_performed: *mut bool,
    pub kind: RequestedGCKind,
}

#[cfg(not(feature = "libv8.so"))]
impl AwaitCollectionBackgroundClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Notify Chromium that this thread is about to block. This allows the
        // thread_pool to spawn a new thread to prevent starvation.
        let _scoped_blocking_call =
            rt::scoped(Platform::create_blocking_scope(V8::get_current_platform(), BlockingType::WillBlock));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(*this).this_).mutex));
        while CollectionRequest::has(&raw const (*(*this).this_).collection_request, (*this).kind) {
            if (*(*this).this_).shutdown_requested {
                *(*this).collection_performed = false;
                return;
            }
            ConditionVariable::wait(&raw mut (*(*this).this_).cv_wakeup, &raw mut (*(*this).this_).mutex);
        }
        // Collection may have been cancelled while blocking for it.
        *(*this).collection_performed = (*(*this).this_).collection_performed;
    }
}

rt::forward!(AwaitCollectionBackgroundClosure as Call: call(this: *const Self) = Self::call);

impl CollectionBarrier {
    /// Stops the TimeToCollection timer when starting the GC.
    pub unsafe fn stop_time_to_collection_timer(this: *mut Self, kind: RequestedGCKind) {
        if CollectionRequest::has(&raw const (*this).collection_request, kind) {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
            let timer = Self::get_timer_for_collection_request(this, kind);
            // The first thread that requests the GC, starts the timer first and *then*
            // parks itself. Since we are in a safepoint here, the timer is always
            // initialized here already.
            check!((*timer).is_started(), c"timer.IsStarted()");
            let delta = ElapsedTimer::elapsed(timer);
            TimedHistogram::add_timed_sample(
                Counters::gc_time_to_collection_on_background(Isolate::counters(Heap::isolate((*this).heap))),
                delta,
            );
            ElapsedTimer::stop(timer);
        }
    }

    pub unsafe fn get_timer_for_collection_request(this: *mut Self, kind: RequestedGCKind) -> *mut ElapsedTimer {
        if kind == requested_gc_kind::LAST_RESORT {
            &raw mut (*this).last_resort_timer
        } else {
            &raw mut (*this).major_timer
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/collection_barrier.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
