// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking-job.cc, src/heap/incremental-marking-job.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION;
use crate::include::v8_platform::{Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional_3;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_43_VALUE, SOURCE_LOCATION_IMPL_658_VALUE, source_location};
use crate::lib::utility::pair;
use crate::src::base::logging::check_3;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{GarbageCollectionReason, GarbageCollector};
use crate::src::copies::lib::memory::make_unique_incremental_marking_job_task;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, IncrementalMarkingLimit};
use crate::src::heap::local_heap::SetCurrentLocalHeapScope;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// The incremental marking job uses platform tasks to perform incremental
/// marking actions (start, step, finalize). The job posts regular foreground
/// tasks or delayed foreground tasks if marking progress allows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJob {
    pub heap: Ptr<Heap>,
    pub user_visible_task_runner: shared_ptr<TaskRunner>,
    pub mutex: Mutex,
    pub scheduled_time: TimeTicks,
    pub pending_task: bool,
}

impl IncrementalMarkingJob {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.mutex.destroy();
        self.user_visible_task_runner.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJobTask {
    pub base: CancelableTask,
    pub isolate: Ptr<Isolate>,
    pub job: Ptr<IncrementalMarkingJob>,
    pub stack_state: EmbedderStackState,
}

rt::derives!(IncrementalMarkingJobTask, base: CancelableTask);

impl IncrementalMarkingJobTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IncrementalMarkingJobTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        job: Ptr<IncrementalMarkingJob>,
        stack_state: EmbedderStackState,
    ) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_JOB_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(INCREMENTAL_MARKING_JOB_TASK_VTABLE, 1));
        self.m().isolate = isolate;
        self.m().job = job;
        self.m().stack_state = stack_state;
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJobTaskVtable {
    pub destroy: unsafe fn(*mut IncrementalMarkingJobTask),
    pub delete: unsafe fn(*mut IncrementalMarkingJobTask),
    pub run: unsafe fn(*mut IncrementalMarkingJobTask),
    pub run_internal: unsafe fn(*mut IncrementalMarkingJobTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static INCREMENTAL_MARKING_JOB_TASK_VTABLE: rt::Const<(
    rt::VTable<IncrementalMarkingJobTaskVtable>,
    rt::VTable<TaskVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncrementalMarkingJobTaskVtable {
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
        offset_to_top: -(offset_of!(IncrementalMarkingJobTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(IncrementalMarkingJobTask, base.base_task))
                    .cast::<IncrementalMarkingJobTask>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(IncrementalMarkingJobTask, base.base_task))
                    .cast::<IncrementalMarkingJobTask>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(IncrementalMarkingJobTask, base.base_task))
                        .cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

impl IncrementalMarkingJob {
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().user_visible_task_runner = heap.get_foreground_task_runner(TaskPriority::UserVisible);
        self.mutex.construct();
        self.m().scheduled_time = TimeTicks::new();
        self.m().pending_task = false;
        check_3!(V8_FLAGS.incremental_marking_task, c"v8_flags.incremental_marking_task");
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Schedules a task. Safe to be called from any thread.
    pub unsafe fn schedule_task(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if self.pending_task || self.heap.is_tearing_down() {
            return;
        }
        let non_nestable_tasks_enabled = self.user_visible_task_runner.dyn_non_nestable_tasks_enabled();
        rt::scoped!(unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>, task = make_unique_incremental_marking_job_task(self.heap.isolate(), self.p(), if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }));
        if non_nestable_tasks_enabled {
            self.user_visible_task_runner.post_non_nestable_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_43_VALUE.p() }),
            );
        } else {
            self.user_visible_task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(task.p()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_658_VALUE.p() }),
            );
        }
        self.m().pending_task = true;
        self.m().scheduled_time = TimeTicks::now();
        if V8_FLAGS.trace_incremental_marking.to_value() {
            self.heap.isolate().print_with_timestamp(c"[IncrementalMarking] Job: Schedule\n".p(), rt::va!());
        }
    }
}

impl IncrementalMarkingJobTask {
    /// CancelableTask overrides.
    pub unsafe fn run_internal(&self) {
        let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(self.isolate()));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(self.isolate()));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(self.isolate()));
        self.isolate().stack_guard().clear_start_incremental_marking();
        let heap = self.isolate().heap_mut();
        {
            let _guard = rt::scoped(MutexGuard::new(self.job.mutex.p()));
            heap.tracer().record_time_to_incremental_marking_task(TimeTicks::now().sub(self.job.scheduled_time));
            self.job.m().scheduled_time = TimeTicks::new();
        }
        rt::object!(
            scope = EmbedderStackStateScope::construct(
                heap,
                EmbedderStackStateOrigin::ImplicitThroughTask,
                self.stack_state
            )
        );
        let incremental_marking = heap.incremental_marking();
        if incremental_marking.is_stopped() {
            let pair { first: limit, second: reason } = heap.incremental_marking_limit_reached();
            if !matches!(limit, IncrementalMarkingLimit::NoLimit) {
                heap.start_incremental_marking(
                    heap.gc_flags_for_incremental_marking(),
                    GarbageCollectionReason::Task,
                    GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
                    GarbageCollector::MARK_COMPACTOR,
                    reason,
                );
            } else if V8_FLAGS.minor_ms.to_value() && V8_FLAGS.concurrent_minor_ms_marking.to_value() {
                heap.start_minor_ms_concurrent_marking_if_needed();
            }
        }
        // Clear this flag after start_incremental_marking() call to avoid scheduling a
        // new task when starting incremental marking from a task.
        {
            let _guard = rt::scoped(MutexGuard::new(self.job.mutex.p()));
            if V8_FLAGS.trace_incremental_marking.to_value() {
                self.job.heap.isolate().print_with_timestamp(c"[IncrementalMarking] Job: Run\n".p(), rt::va!());
            }
            self.job.m().pending_task = false;
        }
        if incremental_marking.is_major_marking() {
            heap.incremental_marking().advance_and_finalize_if_complete();
            if incremental_marking.is_major_marking() {
                if V8_FLAGS.trace_incremental_marking.to_value() {
                    self.isolate().print_with_timestamp(
                        c"[IncrementalMarking] Using regular task based on flags\n".p(),
                        rt::va!(),
                    );
                }
                self.job.schedule_task();
            }
        }
    }
}

impl IncrementalMarkingJob {
    pub unsafe fn current_time_to_task(&self) -> optional_3<TimeDelta> {
        let current_time_to_task = optional_3::<TimeDelta>::new();
        if self.pending_task {
            let now = TimeTicks::now();
            // DCHECK_GE(now, scheduled_time);
            current_time_to_task.emplace::<TimeDelta, _>(Ptr::to(&mut now.sub(self.scheduled_time)));
        }
        current_time_to_task
    }

    /// Returns a weighted average of time to task. For delayed tasks the time to
    /// task is only recorded after the initial delay. In case a task is currently
    /// running, it is added to the average.
    pub unsafe fn average_time_to_task(&self) -> optional_3<TimeDelta> {
        self.heap.tracer().average_time_to_incremental_marking_task()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/incremental_marking_job.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
