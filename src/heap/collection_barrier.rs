// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/collection-barrier.cc, src/heap/collection-barrier.h

use std::ptr;
use crate::include::v8_platform::{BlockingType, Task, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_864_VALUE, source_location};
use crate::src::base::logging::check;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::globals::{RequestedGCKind, requested_gc_kind};
use crate::src::copies::lib::memory::make_unique_background_collection_interrupt_task;
use crate::src::execution::isolate::{ExecutionAccess, SetCurrentIsolateScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::{LocalHeap, SetCurrentLocalHeapScope};
use crate::src::init::v8::V8;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// This class stops and resumes all background threads waiting for GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionBarrier {
    pub heap: Ptr<Heap>,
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
    pub unsafe fn destroy(&self) {
        self.foreground_task_runner.destroy();
        self.cv_wakeup.destroy();
        self.mutex.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionRequest {
    pub state: atomic<u8, __atomic_base<u8>>,
}

impl CollectionRequest {
    #[inline]
    pub unsafe fn new() -> Self { Self { state: atomic::from_value(0) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundCollectionInterruptTask {
    pub base: CancelableTask,
    pub heap: Ptr<Heap>,
}

rt::derives!(BackgroundCollectionInterruptTask, base: CancelableTask);

impl BackgroundCollectionInterruptTask {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        CancelableTask::construct(self, heap.isolate());
        self.m().vptr = Ptr::new(rt::table!(BACKGROUND_COLLECTION_INTERRUPT_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(BACKGROUND_COLLECTION_INTERRUPT_TASK_VTABLE, 1));
        self.m().heap = heap;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<BackgroundCollectionInterruptTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(&self) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.heap.isolate()));
        let _local_heap_scope = rt::scoped(SetCurrentLocalHeapScope::new(self.heap.isolate()));
        self.heap.perform_requested_gc(self.heap.isolate().main_thread_local_heap());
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
        type_info: ptr::null(),
        slots: BackgroundCollectionInterruptTaskVtable {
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
        offset_to_top: -(offset_of!(BackgroundCollectionInterruptTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
                    .cast::<BackgroundCollectionInterruptTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
                    .cast::<BackgroundCollectionInterruptTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(BackgroundCollectionInterruptTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl CollectionRequest {
    /// Sets `kind` flag and returns true if a flag of equal or higher priority
    /// was previously set.
    pub unsafe fn set(&self, kind: RequestedGCKind) -> bool {
        let previous_state = self.state.fetch_or(kind, MEMORY_ORDER_RELAXED);
        previous_state >= kind
    }

    /// Clears `kind` and any lower priority flag and returns true if `kind` was
    /// previously set.
    pub unsafe fn clear(&self, kind: RequestedGCKind) -> bool {
        let previous_state = self.state.fetch_and(!(kind | kind.wrapping_sub(1)), MEMORY_ORDER_RELAXED);
        (previous_state & kind) != 0
    }

    /// Clear all flags.
    pub unsafe fn clear_all(&self) { self.state.store(0, MEMORY_ORDER_RELAXED); }

    /// Returns whether `kind` flag was set.
    pub unsafe fn has(&self, kind: RequestedGCKind) -> bool { (self.state.load(MEMORY_ORDER_RELAXED) & kind) != 0 }

    /// Returns true if any flag is set.
    pub unsafe fn has_any(&self) -> bool { self.state.load(MEMORY_ORDER_RELAXED) != 0 }

    /// Returns the highest priority flag if any, or std::nullopt.
    pub unsafe fn get(&self) -> optional_2<u8> {
        let state = self.state.load(MEMORY_ORDER_RELAXED);
        if (state & requested_gc_kind::LAST_RESORT) != 0 {
            return optional_2::from_value(requested_gc_kind::LAST_RESORT);
        } else if (state & requested_gc_kind::MAJOR) != 0 {
            return optional_2::from_value(requested_gc_kind::MAJOR);
        }
        optional_2::from_nullopt_t(NULLOPT)
    }
}

impl CollectionBarrier {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, mut foreground_task_runner: shared_ptr<TaskRunner>) {
        let _foreground_task_runner = rt::guard(foreground_task_runner.p());
        self.m().heap = heap;
        self.mutex.construct();
        self.cv_wakeup.construct();
        self.m().major_timer = ElapsedTimer::new();
        self.m().last_resort_timer = ElapsedTimer::new();
        self.m().collection_request = CollectionRequest::new();
        self.m().collection_performed = false;
        self.m().shutdown_requested = false;
        self.m().foreground_task_runner = shared_ptr::new_copy(foreground_task_runner);
    }

    /// Returns the requested collection kind if any.
    pub unsafe fn requested_gc(&self) -> optional_2<u8> { self.collection_request.get() }

    /// Requests a GC from the main thread. Returns whether GC was successfully
    /// requested. Requesting a GC can fail when isolate shutdown was already
    /// initiated.
    pub unsafe fn try_request_gc(&self, kind: RequestedGCKind) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.shutdown_requested {
            return false;
        }
        let already_requested = self.collection_request.set(kind);
        // Each kind has its own timer, so start it even when a higher priority GC is
        // already pending (in which case `already_requested` is true). Without
        // starting it here, a thread requesting kMajor while kLastResort is already
        // pending would leave major_timer unstarted and trip the timer CHECKs in
        // await_collection_background() / stop_time_to_collection_timer().
        let timer = self.get_timer_for_collection_request(kind);
        if !timer.is_started() {
            timer.start();
        }
        // The first thread that requests this kind of GC needs to activate the stack
        // guard and post the task.
        if !already_requested {
            let isolate = self.heap.isolate();
            let _access = rt::scoped(ExecutionAccess::new(isolate));
            isolate.stack_guard().request_gc();
            self.foreground_task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_background_collection_interrupt_task(
                    Ptr::to(&mut rt::scoped(make_unique_background_collection_interrupt_task(self.heap)).0),
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_864_VALUE.p() }),
            );
        }
        true
    }

    /// Resumes all threads waiting for GC when tear down starts.
    pub unsafe fn notify_shutdown_requested(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.major_timer.is_started() {
            self.major_timer.stop();
        }
        if self.last_resort_timer.is_started() {
            self.last_resort_timer.stop();
        }
        self.m().shutdown_requested = true;
        self.cv_wakeup.notify_all();
    }

    /// Resumes threads waiting for collection of `kind`.
    pub unsafe fn resume_threads_awaiting_collection(&self, kind: RequestedGCKind) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::dcheck!(!self.get_timer_for_collection_request(kind).is_started());
        let was_requested = self.collection_request.clear(kind);
        if was_requested {
            self.m().collection_performed = true;
            self.cv_wakeup.notify_all();
        }
    }

    /// Cancels collection if one was requested and resumes threads waiting for GC.
    pub unsafe fn cancel_collection_and_resume_threads(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.major_timer.is_started() {
            self.major_timer.stop();
        }
        if self.last_resort_timer.is_started() {
            self.last_resort_timer.stop();
        }
        self.collection_request.clear_all();
        self.m().collection_performed = false;
        self.cv_wakeup.notify_all();
    }

    /// This is the method use by background threads to request and wait for GC of
    /// `kind`. Returns whether a GC was performed.
    pub unsafe fn await_collection_background(&self, local_heap: Ptr<LocalHeap>, kind: RequestedGCKind) -> bool {
        {
            // Update flag before parking this thread, this guarantees that the flag is
            // set before the next GC.
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            if self.shutdown_requested {
                return false;
            }
            // Collection was cancelled by the main thread.
            if !self.collection_request.has(kind) {
                return false;
            }
            check!(
                self.get_timer_for_collection_request(kind).is_started(),
                c"GetTimerForCollectionRequest(kind).IsStarted()"
            );
        }
        let mut collection_performed = false;
        local_heap.execute_while_parked(AwaitCollectionBackgroundClosure {
            this_: self.p(),
            collection_performed: collection_performed.p(),
            kind,
        });
        collection_performed
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitCollectionBackgroundClosure {
    pub this_: Ptr<CollectionBarrier>,
    pub collection_performed: Ptr<bool>,
    pub kind: RequestedGCKind,
}

#[cfg(not(feature = "libv8.so"))]
impl AwaitCollectionBackgroundClosure {
    #[inline]
    pub unsafe fn call(&self) {
        // Notify Chromium that this thread is about to block. This allows the
        // thread_pool to spawn a new thread to prevent starvation.
        let _scoped_blocking_call =
            rt::scoped(V8::get_current_platform().create_blocking_scope(BlockingType::WillBlock));
        let _guard = rt::scoped(MutexGuard::new(self.this_.mutex.p()));
        while self.this_.collection_request.has(self.kind) {
            if self.this_.shutdown_requested {
                *self.collection_performed.m() = false;
                return;
            }
            self.this_.cv_wakeup.wait(self.this_.mutex.p());
        }
        // Collection may have been cancelled while blocking for it.
        *self.collection_performed.m() = self.this_.collection_performed;
    }
}

impl CollectionBarrier {
    /// Stops the TimeToCollection timer when starting the GC.
    pub unsafe fn stop_time_to_collection_timer(&self, kind: RequestedGCKind) {
        if self.collection_request.has(kind) {
            let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
            let timer = self.get_timer_for_collection_request(kind);
            // The first thread that requests the GC, starts the timer first and *then*
            // parks itself. Since we are in a safepoint here, the timer is always
            // initialized here already.
            check!(timer.is_started(), c"timer.IsStarted()");
            let delta = timer.elapsed();
            self.heap.isolate().counters().gc_time_to_collection_on_background().add_timed_sample(delta);
            timer.stop();
        }
    }

    pub unsafe fn get_timer_for_collection_request(&self, kind: RequestedGCKind) -> Ptr<ElapsedTimer> {
        if kind == requested_gc_kind::LAST_RESORT { self.last_resort_timer.p() } else { self.major_timer.p() }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/collection_barrier.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
