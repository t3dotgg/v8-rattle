// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/incremental-marking-job.cc, src/heap/incremental-marking-job.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION;
use crate::include::v8_maybe::Dtor;
use crate::include::v8_platform::{Task, TaskPriority, TaskRunner, TaskVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::memory::{Delete, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_791_VALUE, SOURCE_LOCATION_IMPL_9_VALUE, source_location};
use crate::lib::utility::pair;
use crate::src::base::logging::check_3;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::common::globals::{GarbageCollectionReason, GarbageCollector};
use crate::src::copies::lib::memory::make_unique_incremental_marking_job_task;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::execution::stack_guard::StackGuard;
use crate::src::execution::vm_state::VMState;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, IncrementalMarkingLimit};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::SetCurrentLocalHeapScope;
use crate::src::tasks::cancelable_task::CancelableTask;
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;

/// The incremental marking job uses platform tasks to perform incremental
/// marking actions (start, step, finalize). The job posts regular foreground
/// tasks or delayed foreground tasks if marking progress allows.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJob {
    pub heap: *mut Heap,
    pub user_visible_task_runner: shared_ptr<TaskRunner>,
    pub mutex: Mutex,
    pub scheduled_time: TimeTicks,
    pub pending_task: bool,
}

impl IncrementalMarkingJob {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).mutex);
        shared_ptr::destroy(&raw mut (*this).user_visible_task_runner);
    }
}

rt::forward!(IncrementalMarkingJob as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingJobTask {
    pub base: CancelableTask,
    pub isolate: *mut Isolate,
    pub job: *mut IncrementalMarkingJob,
    pub stack_state: EmbedderStackState,
}

impl IncrementalMarkingJobTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IncrementalMarkingJobTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }
}

rt::forward!(IncrementalMarkingJobTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl IncrementalMarkingJobTask {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        job: *mut IncrementalMarkingJob,
        stack_state: EmbedderStackState,
    ) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr = rt::table!(INCREMENTAL_MARKING_JOB_TASK_VTABLE);
        (*this).base.base_task.vptr = rt::table!(INCREMENTAL_MARKING_JOB_TASK_VTABLE, 1);
        (*this).isolate = isolate;
        (*this).job = job;
        (*this).stack_state = stack_state;
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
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
            destroy: IncrementalMarkingJobTask::destroy,
            delete: |p0| unsafe {
                IncrementalMarkingJobTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: IncrementalMarkingJobTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(IncrementalMarkingJobTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                IncrementalMarkingJobTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJobTask, base.base_task))
                        as *mut IncrementalMarkingJobTask,
                )
            },
            delete: |p0| unsafe {
                IncrementalMarkingJobTask::destroy(
                    (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJobTask, base.base_task))
                        as *mut IncrementalMarkingJobTask,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(IncrementalMarkingJobTask, base.base_task)) as *mut rt::c_void
                );
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

impl IncrementalMarkingJob {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).user_visible_task_runner = Heap::get_foreground_task_runner(heap, TaskPriority::UserVisible);
        Mutex::construct(&raw mut (*this).mutex);
        (*this).scheduled_time = TimeTicks::new();
        (*this).pending_task = false;
        check_3!(V8_FLAGS.incremental_marking_task, c"v8_flags.incremental_marking_task");
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(IncrementalMarkingJob as Construct<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

#[cfg(not(feature = "libv8.so"))]
impl IncrementalMarkingJob {
    /// Schedules a task. Safe to be called from any thread.
    pub unsafe fn schedule_task(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if (*this).pending_task || Heap::is_tearing_down((*this).heap) {
            return;
        }
        let non_nestable_tasks_enabled =
            TaskRunner::dyn_non_nestable_tasks_enabled((*this).user_visible_task_runner.arrow());
        rt::scoped!(unique_ptr<IncrementalMarkingJobTask, default_delete<IncrementalMarkingJobTask>>, task = make_unique_incremental_marking_job_task(Heap::isolate((*this).heap), this, if non_nestable_tasks_enabled { EmbedderStackState::NoHeapPointers } else { EmbedderStackState::MayContainHeapPointers }));
        if non_nestable_tasks_enabled {
            TaskRunner::post_non_nestable_task(
                (*this).user_visible_task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_9_VALUE.p() }),
            );
        } else {
            TaskRunner::post_task(
                (*this).user_visible_task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_incremental_marking_job_task(&raw mut task),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_791_VALUE.p() }),
            );
        }
        (*this).pending_task = true;
        (*this).scheduled_time = TimeTicks::now();
        if V8_FLAGS.trace_incremental_marking.to_value() {
            Isolate::print_with_timestamp(
                Heap::isolate((*this).heap),
                c"[IncrementalMarking] Job: Schedule\n".as_ptr(),
                rt::va!(),
            );
        }
    }
}

impl IncrementalMarkingJobTask {
    /// CancelableTask overrides.
    pub unsafe fn run_internal(this: *mut Self) {
        let _state = rt::scoped(VMState::<{ StateTag::GC as u16 }>::new(Self::isolate(this)));
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Self::isolate(this)));
        let _thread_local_scope = rt::scoped(SetCurrentLocalHeapScope::new(Self::isolate(this)));
        StackGuard::clear_start_incremental_marking(Isolate::stack_guard(Self::isolate(this)));
        let heap = Isolate::heap_mut(Self::isolate(this));
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*(*this).job).mutex));
            GCTracer::record_time_to_incremental_marking_task(
                Heap::tracer(heap),
                TimeTicks::now().base.sub((*(*this).job).scheduled_time),
            );
            (*(*this).job).scheduled_time = TimeTicks::new();
        }
        rt::object!(
            scope = EmbedderStackStateScope::construct(
                heap,
                EmbedderStackStateOrigin::ImplicitThroughTask,
                (*this).stack_state
            )
        );
        let incremental_marking = Heap::incremental_marking(heap);
        if IncrementalMarking::is_stopped(incremental_marking) {
            let pair { first: limit, second: reason } = Heap::incremental_marking_limit_reached(heap);
            if !matches!(limit, IncrementalMarkingLimit::NoLimit) {
                Heap::start_incremental_marking(
                    heap,
                    Heap::gc_flags_for_incremental_marking(heap),
                    GarbageCollectionReason::Task,
                    GC_CALLBACK_SCHEDULE_IDLE_GARBAGE_COLLECTION,
                    GarbageCollector::MARK_COMPACTOR,
                    reason,
                );
            } else if V8_FLAGS.minor_ms.to_value() && V8_FLAGS.concurrent_minor_ms_marking.to_value() {
                Heap::start_minor_ms_concurrent_marking_if_needed(heap);
            }
        }
        // Clear this flag after start_incremental_marking() call to avoid scheduling a
        // new task when starting incremental marking from a task.
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*(*this).job).mutex));
            if V8_FLAGS.trace_incremental_marking.to_value() {
                Isolate::print_with_timestamp(
                    Heap::isolate((*(*this).job).heap),
                    c"[IncrementalMarking] Job: Run\n".as_ptr(),
                    rt::va!(),
                );
            }
            (*(*this).job).pending_task = false;
        }
        if IncrementalMarking::is_major_marking(incremental_marking) {
            IncrementalMarking::advance_and_finalize_if_complete(Heap::incremental_marking(heap));
            if IncrementalMarking::is_major_marking(incremental_marking) {
                if V8_FLAGS.trace_incremental_marking.to_value() {
                    Isolate::print_with_timestamp(
                        Self::isolate(this),
                        c"[IncrementalMarking] Using regular task based on flags\n".as_ptr(),
                        rt::va!(),
                    );
                }
                IncrementalMarkingJob::schedule_task((*this).job);
            }
        }
    }
}

impl IncrementalMarkingJob {
    pub unsafe fn current_time_to_task(this: *const Self) -> optional<TimeDelta> {
        let mut current_time_to_task = optional::<TimeDelta>::new();
        if (*this).pending_task {
            let now = TimeTicks::now();
            // DCHECK_GE(now, scheduled_time);
            optional::emplace(&raw mut current_time_to_task, &mut now.base.sub((*this).scheduled_time));
        }
        current_time_to_task
    }

    /// Returns a weighted average of time to task. For delayed tasks the time to
    /// task is only recorded after the initial delay. In case a task is currently
    /// running, it is added to the average.
    pub unsafe fn average_time_to_task(this: *const Self) -> optional<TimeDelta> {
        GCTracer::average_time_to_incremental_marking_task(Heap::tracer((*this).heap))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/incremental_marking_job.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
